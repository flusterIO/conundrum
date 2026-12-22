/** Styles inside `<cdrm-network>`'s shadow root. The app's theme variables reach in here. */
export const NETWORK_CSS = `
:host { display: block; position: relative; height: 28rem; overflow: hidden; }
:host([hidden]) { display: none; }
.canvas { position: absolute; inset: 0; cursor: grab; opacity: 0; transition: opacity 0.4s; }
.canvas.ready { opacity: 1; }
.canvas:active { cursor: grabbing; }
.canvas .clickable { cursor: pointer; }
.canvas .float-tooltip-kap, .canvas .scene-nav-info { display: none; }
.status { position: absolute; inset: 0; display: grid; place-items: center; font-size: 0.875rem; opacity: 0.7; pointer-events: none; }
.toolbar { position: absolute; top: 0.25rem; right: 0.25rem; display: flex; gap: 0.125rem; opacity: 0; transition: opacity 0.2s; }
:host(:hover) .toolbar, .toolbar:focus-within { opacity: 1; }
@media (hover: none) { .toolbar { opacity: 1; } }
.toolbar button { all: unset; box-sizing: border-box; display: grid; place-items: center; width: 1.75rem; height: 1.75rem; border-radius: 0.375rem; cursor: pointer; opacity: 0.5; }
.toolbar button:hover, .toolbar button:focus-visible { opacity: 1; background: color-mix(in srgb, currentColor 10%, transparent); }
.toolbar button:focus-visible { outline: 2px solid currentColor; outline-offset: -2px; }
.toolbar svg { width: 1rem; height: 1rem; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
.legend { position: absolute; left: 0.75rem; bottom: 0.5rem; display: flex; flex-wrap: wrap; gap: 0.25rem 0.875rem; margin: 0; padding: 0; list-style: none; font-size: 0.75rem; pointer-events: none; }
.legend li { display: flex; align-items: center; gap: 0.375rem; }
.legend i { width: 0.625rem; height: 0.625rem; border-radius: 50%; }
.notes { position: absolute; width: 1px; height: 1px; margin: 0; padding: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
@media (prefers-reduced-motion: reduce) { .canvas, .toolbar { transition: none; } }
@media print { .toolbar { display: none; } }
`;
