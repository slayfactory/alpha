import {createRoot, type Root} from 'react-dom/client';
import {Funnel} from './components/Funnel';
import './funnel.css';

// Мост со страницей (tk741_trades.js, renderFunnel): P42Funnel.mount(элемент #funnel-root) — один раз; данные — data/funnel.json (tk749_report.py).
let root: Root | null = null;
(window as any).P42Funnel = {
  mount(el: HTMLElement) {
    if (root) return;
    root = createRoot(el);
    root.render(<Funnel />);
  },
};
