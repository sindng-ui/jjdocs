/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        canvas: '#0b0f19',
        surface: '#121826',
        elevated: '#1a2235',
        borderline: '#243047',
      },
    },
  },
  plugins: [],
};
