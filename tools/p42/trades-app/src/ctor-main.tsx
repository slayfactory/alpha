import {createRoot, type Root} from 'react-dom/client';
import {Ctor} from './ctor/Ctor';
import './ctor/ctor.css';

// TK-776b: мост со страницей (tk593_template.html, renderCtor): P42Ctor.mount(элемент #ctor-root) — один раз; данные — /api/ctor/live, data/config/run.json, data/equity/runs/<метка>.json.
let root: Root | null = null;
(window as any).P42Ctor = {
  mount(el: HTMLElement) {
    if (root) return;
    root = createRoot(el);
    root.render(<Ctor />);
  },
};
