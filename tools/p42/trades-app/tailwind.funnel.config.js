// Цвета — переменные страницы (tk593_template.html: :root и html.dark), своих у приложения нет: тема переключается на странице.
// TK-749: тот же набор стилей, что у «Сделок», но свой пакет (funnel.js / funnel.css) и свой корень #funnel-root: «Сделки» (trades.js) не пересобираются при выкладке «Воронки». Стили ограничены корнем #funnel-root, preflight выключен — остальная страница не затрагивается.
export default {
  darkMode: 'class',
  important: '#funnel-root',
  content: ['./src/components/Funnel.tsx', './src/components/Builder.tsx', './src/components/SetupChart.tsx', './src/components/ui/**/*.tsx', './src/lib/**/*.ts', './src/funnel-main.tsx'],
  corePlugins: {preflight: false},
  theme: {
    extend: {
      screens: {mob: {max: '640px'}},
      colors: {
        background: 'var(--bg)', foreground: 'var(--fg)',
        card: {DEFAULT: 'var(--card)', foreground: 'var(--fg)'},
        popover: {DEFAULT: 'var(--card)', foreground: 'var(--fg)'},
        muted: {DEFAULT: 'var(--muted)', foreground: 'var(--mfg)'},
        accent: {DEFAULT: 'var(--hover)', foreground: 'var(--fg)'},
        primary: {DEFAULT: 'var(--fg)', foreground: 'var(--onfg)'},
        secondary: {DEFAULT: 'var(--muted)', foreground: 'var(--fg)'},
        border: 'var(--border)', input: 'var(--border)', ring: 'var(--accent)',
        brand: 'var(--accent)', hi: 'var(--hi)',
      },
      borderRadius: {lg: 'var(--r)', md: 'calc(var(--r) - 4px)', sm: 'calc(var(--r) - 8px)'},
    },
  },
  plugins: [],
};
