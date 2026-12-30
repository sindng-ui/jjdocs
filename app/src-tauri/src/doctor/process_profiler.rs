use crate::doctor::models::{ProcessDelta, ProcessStat};
use crate::doctor::security_detector::match_security_process;
use std::collections::HashMap;

#[cfg(windows)]
#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    _pad: u32,
    buffer: *const u16,
}

/// Exact 64-bit Windows `SYSTEM_PROCESS_INFORMATION` layout (256 bytes).
/// Read-only enumeration via `ntdll!NtQuerySystemInformation(5)` captures CPU & I/O
/// counters for ALL processes (including PPL-protected AV/EDR) without `OpenProcess`.
#[cfg(windows)]
#[repr(C)]
struct SystemProcessInformation {
    next_entry_offset: u32,
    number_of_threads: u32,
    working_set_private_size: i64,
    hard_fault_count: u32,
    number_of_threads_high_watermark: u32,
    cycle_time: u64,
    create_time: i64,
    user_time: i64,
    kernel_time: i64,
    image_name: UnicodeString,
    base_priority: i32,
    _pad_priority: u32,
    unique_process_id: usize,
    inherited_from_unique_process_id: usize,
    handle_count: u32,
    session_id: u32,
    unique_process_key: usize,
    peak_virtual_size: usize,
    virtual_size: usize,
    page_fault_count: u32,
    _pad_fault: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_page_count: usize,
    read_operation_count: i64,
    write_operation_count: i64,
    other_operation_count: i64,
    read_transfer_count: i64,
    write_transfer_count: i64,
    other_transfer_count: i64,
}

#[cfg(windows)]
pub fn snapshot_processes() -> Vec<ProcessStat> {
    use std::ffi::c_void;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

    const SYSTEM_PROCESS_INFORMATION_CLASS: u32 = 5;
    const STATUS_INFO_LENGTH_MISMATCH: i32 = -1073741820; // 0xC0000004
    const MAX_BUFFER_BYTES: usize = 32 * 1024 * 1024;

    type FnNtQuerySystemInformation =
        unsafe extern "system" fn(u32, *mut c_void, u32, *mut u32) -> i32;

    let dll_w: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
    unsafe {
        let hmod = GetModuleHandleW(dll_w.as_ptr());
        if hmod.is_null() {
            return Vec::new();
        }
        let Some(proc_ptr) = GetProcAddress(hmod, b"NtQuerySystemInformation\0".as_ptr()) else {
            return Vec::new();
        };
        let nt_query: FnNtQuerySystemInformation = std::mem::transmute(proc_ptr);

        let mut buf_len: usize = 512 * 1024;
        let mut buffer: Vec<u8> = vec![0u8; buf_len];

        loop {
            let mut return_len: u32 = 0;
            let status = nt_query(
                SYSTEM_PROCESS_INFORMATION_CLASS,
                buffer.as_mut_ptr() as *mut c_void,
                buffer.len() as u32,
                &mut return_len,
            );
            if status == 0 {
                break;
            }
            if status == STATUS_INFO_LENGTH_MISMATCH {
                buf_len = (return_len as usize).max(buf_len * 2) + 64 * 1024;
                if buf_len > MAX_BUFFER_BYTES {
                    return Vec::new();
                }
                buffer.resize(buf_len, 0);
            } else {
                return Vec::new();
            }
        }

        let mut stats = Vec::new();
        let mut offset: usize = 0;
        let struct_size = std::mem::size_of::<SystemProcessInformation>();

        while offset + struct_size <= buffer.len() {
            let info = &*(buffer.as_ptr().add(offset) as *const SystemProcessInformation);
            let pid = info.unique_process_id as u32;
            let name = if !info.image_name.buffer.is_null() && info.image_name.length > 0 {
                let slice = std::slice::from_raw_parts(
                    info.image_name.buffer,
                    (info.image_name.length / 2) as usize,
                );
                String::from_utf16_lossy(slice)
            } else if pid == 0 {
                "System Idle Process".to_string()
            } else {
                "System".to_string()
            };

            // 100-nanosecond units -> milliseconds
            let total_100ns = info.user_time.max(0) as u64 + info.kernel_time.max(0) as u64;
            let cpu_ms = total_100ns / 10_000;

            stats.push(ProcessStat {
                pid,
                name,
                cpu_ms,
                read_ops: info.read_operation_count.max(0) as u64,
                write_ops: info.write_operation_count.max(0) as u64,
                other_ops: info.other_operation_count.max(0) as u64,
                read_bytes: info.read_transfer_count.max(0) as u64,
                write_bytes: info.write_transfer_count.max(0) as u64,
                working_set_bytes: info.working_set_size as u64,
            });

            if info.next_entry_offset == 0 {
                break;
            }
            let next = offset.saturating_add(info.next_entry_offset as usize);
            if next <= offset || next >= buffer.len() {
                break;
            }
            offset = next;
        }
        stats
    }
}

#[cfg(not(windows))]
pub fn snapshot_processes() -> Vec<ProcessStat> {
    Vec::new()
}

pub fn logical_cpu_count() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
}

pub fn compute_process_deltas(
    before: &[ProcessStat],
    after: &[ProcessStat],
    elapsed_ms: u64,
    logical_cpus: usize,
    limit: usize,
) -> Vec<ProcessDelta> {
    let before_map: HashMap<u32, &ProcessStat> = before.iter().map(|p| (p.pid, p)).collect();
    let denom = (elapsed_ms.max(1) as f64) * (logical_cpus.max(1) as f64);
    let self_pid = std::process::id();

    let mut deltas = Vec::new();
    for cur in after {
        if cur.pid == 0 || cur.pid == self_pid {
            continue;
        }
        let Some(prev) = before_map.get(&cur.pid) else {
            continue;
        };
        let cpu_delta_ms = cur.cpu_ms.saturating_sub(prev.cpu_ms);
        let prev_ops = prev.read_ops + prev.write_ops + prev.other_ops;
        let cur_ops = cur.read_ops + cur.write_ops + cur.other_ops;
        let io_ops_delta = cur_ops.saturating_sub(prev_ops);
        let prev_bytes = prev.read_bytes + prev.write_bytes;
        let cur_bytes = cur.read_bytes + cur.write_bytes;
        let io_bytes_delta = cur_bytes.saturating_sub(prev_bytes);

        if cpu_delta_ms == 0 && io_ops_delta == 0 {
            continue;
        }

        let cpu_percent = ((cpu_delta_ms as f64) / denom * 100.0).min(100.0);
        let sig = match_security_process(&cur.name);
        deltas.push(ProcessDelta {
            pid: cur.pid,
            name: cur.name.clone(),
            cpu_delta_ms,
            cpu_percent: (cpu_percent * 10.0).round() / 10.0,
            io_ops_delta,
            io_bytes_delta,
            working_set_bytes: cur.working_set_bytes,
            security_category: sig.map(|s| s.category.to_string()),
            vendor: sig.map(|s| s.vendor.to_string()),
        });
    }

    deltas.sort_by(|a, b| {
        let a_score = (a.cpu_delta_ms as f64 * 10.0)
            + (a.io_ops_delta as f64 * 0.25)
            + if a.security_category.is_some() { 50.0 } else { 0.0 };
        let b_score = (b.cpu_delta_ms as f64 * 10.0)
            + (b.io_ops_delta as f64 * 0.25)
            + if b.security_category.is_some() { 50.0 } else { 0.0 };
        b_score
            .partial_cmp(&a_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    deltas.truncate(limit);
    deltas
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn x64_system_process_information_offsets_match_windows_abi() {
        assert_eq!(size_of::<SystemProcessInformation>(), 256);
        assert_eq!(offset_of!(SystemProcessInformation, image_name), 0x38);
        assert_eq!(offset_of!(SystemProcessInformation, unique_process_id), 0x50);
        assert_eq!(offset_of!(SystemProcessInformation, working_set_size), 0x90);
        assert_eq!(offset_of!(SystemProcessInformation, read_operation_count), 0xD0);
        assert_eq!(offset_of!(SystemProcessInformation, other_transfer_count), 0xF8);
    }

    #[test]
    fn live_snapshot_finds_current_process_with_memory() {
        let procs = snapshot_processes();
        assert!(!procs.is_empty(), "NtQuerySystemInformation returned empty");
        let my_pid = std::process::id();
        let me = procs.iter().find(|p| p.pid == my_pid);
        assert!(me.is_some(), "Current PID {} not found in snapshot", my_pid);
        let me = me.unwrap();
        assert!(!me.name.is_empty(), "Process image name should be non-empty");
        assert!(me.working_set_bytes > 0, "WorkingSetSize should be > 0");
    }
}
