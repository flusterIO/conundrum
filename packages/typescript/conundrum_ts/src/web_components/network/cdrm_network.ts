/**
 * `<cdrm-network>`: an interactive 3D graph of related notes, drawn with `3d-force-graph`.
 *
 * ```html
 * <cdrm-network href="fluster-asset://network/some-note" strategies="link tag"></cdrm-network>
 * ```
 *
 * Attributes:
 * - `href`: the network's URL, without strategies. The host answers with `NetworkData`.
 * - `strategies`: `link`, `topic`, `subject`, `bib-entry` and `tag`, separated by spaces. Or `all`,
 *   every note and every link, which needs no origin. With a URL that names no note, `tag`, `topic`
 *   and `subject` show the whole library, each one a labeled hub with its notes around it.
 * - `theme`: the colors for each mode, `{"light": ["#2563eb", …], "dark": […]}`. CSS variables work.
 * - `zoom`: how close the network starts. 1, the default, fits all of it; 2 is twice as close, and
 *   looks at the origin. The reader can still zoom, and "Fit to view" shows all of it.
 *
 * With one strategy, notes are colored by how many links they are from the origin. With several,
 * they're colored by strategy, and there's a legend. With `all`, each group of connected notes has a
 * color. With hubs, each hub and its notes do. Clicking a hub sends `NETWORK_GROUP_CLICK`.
 *
 * Drag to turn, right-drag to pan, scroll to zoom, drag a note to move it. Pointing at a note
 * highlights its neighbors. Clicking one sends the same event as a link to a note
 * (`ConundrumWebEvents.NoteLinkClick`), so the host opens it the same way.
 *
 * To work on this without Rust: `pnpm dev`, then open `/dev/network.html`.
 */
import type { ForceGraph3DInstance } from "3d-force-graph";
import type { Object3D } from "three";
import type SpriteText from "three-spritetext";
import { ConundrumWebEvents } from "../../code_gen/typeshare/conundrum";
import { isDark, resolveColor, withAlpha } from "../../component_glue/plot/draw_plots";
import {
    ALL_NOTES,
    depthsOf,
    gather,
    groupsOf,
    HUB_LABEL,
    hubColorsOf,
    hubsOf,
    labelHeight,
    LARGE_LABEL,
    loadNetwork,
    MAX_LABELS,
    neighborsOf,
    NETWORK_STRATEGIES,
    parseStrategies,
    parseZoom,
    STRATEGY_LABELS,
    type NetworkData,
    type NetworkHubKind,
    type NetworkNode,
    type NetworkStrategyName,
    type RequestedStrategy,
} from "./network_data";
import { NETWORK_CSS } from "./network_styles";

type GraphNode = NetworkNode & {
    x?: number;
    y?: number;
    z?: number;
    label?: SpriteText;
    /** The note's dot, set by the library. */
    __threeObj?: Object3D;
};
type GraphLink = {
    source: string | GraphNode;
    target: string | GraphNode;
    strategy: NetworkStrategyName;
};
type Graph = ForceGraph3DInstance<GraphNode, GraphLink>;
type Point = { x: number; y: number; z: number };

const NODE_SIZE = 4;
const ORIGIN_VOLUME = 3;
const LARGEST_HUB_VOLUME = 16;
/** How visible everything but the highlighted notes is. */
const DIMMED = 0.15;
const LINK_ALPHA = 0.45;
const FIT_PADDING = 8;

const ICONS = {
    in: "M12 5v14M5 12h14",
    out: "M5 12h14",
    fit: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5",
};

/** The window event sent when a hub is clicked. */
export const NETWORK_GROUP_CLICK = "cdrm-network-group-click";
export interface NetworkGroupClickDetail {
    kind: NetworkHubKind;
    /** The tag, topic or subject. */
    title: string;
}

const endId = (end: string | GraphNode) => (typeof end === "string" ? end : end.id);

/** `rgb(…)` for any color the browser knows: three.js can't read `oklch()` and the like. */
function toRgb(color: string): string {
    const context = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    if (!context) return color;
    context.fillStyle = color;
    context.fillRect(0, 0, 1, 1);
    const [r, g, b] = context.getImageData(0, 0, 1, 1).data;
    return `rgb(${r}, ${g}, ${b})`;
}

// Importing this without a DOM (server rendering) must not throw.
const Base = (typeof HTMLElement === "undefined" ? class {} : HTMLElement) as typeof HTMLElement;

export class ConundrumNetwork extends Base {
    static readonly elementName = "cdrm-network";
    static readonly observedAttributes = ["href", "strategies", "theme", "zoom"];

    private graph?: Graph;
    private request?: AbortController;
    private data?: NetworkData;
    /** Not named after its attribute: React sets a property instead when there is one. */
    private requested: RequestedStrategy[] = ["link"];
    private createLabel?: (node: GraphNode) => SpriteText;
    private neighbors = new Map<string, Set<string>>();
    /** The hubs whose labels always show. */
    private labeledHubs = new Set<string>();
    /** Each note's place in the color theme. */
    private colorIndex = new Map<string, number>();
    private colors: string[] = [];
    private textColor = "rgb(0, 0, 0)";
    private highlighted: string | null = null;
    private observers: { disconnect(): void }[] = [];

    connectedCallback(): void {
        void this.load();
    }

    disconnectedCallback(): void {
        this.request?.abort();
        this.clear();
    }

    attributeChangedCallback(name: string, before: string | null, after: string | null): void {
        if (!this.isConnected || before === after) return;
        if (name === "theme") {
            this.recolor();
        } else if (name === "zoom") {
            this.frame(0);
        } else {
            void this.load();
        }
    }

    /** Asks the host for the network again and redraws it. */
    async load(): Promise<void> {
        this.request?.abort();
        const { signal } = (this.request = new AbortController());
        const href = this.getAttribute("href");
        if (!href) {
            this.showStatus("No network to show.");
            return;
        }
        this.showStatus("Loading…");
        this.requested = parseStrategies(this.getAttribute("strategies"));
        try {
            // three.js is large, so it's only loaded by pages with a network.
            const [data, { default: ForceGraph3D }, { default: Label }] = await Promise.all([
                loadNetwork(href, this.requested, signal),
                import("3d-force-graph"),
                import("three-spritetext"),
            ]);
            if (signal.aborted) return;
            if (data.nodes.length === 0) {
                this.showStatus(this.emptyMessage(data));
                return;
            }
            this.draw(data, ForceGraph3D, Label);
        } catch (error) {
            if (!signal.aborted) {
                this.showStatus(error instanceof Error ? error.message : "The network couldn't be drawn.");
            }
        }
    }

    private get showsAll(): boolean {
        return this.requested.includes(ALL_NOTES);
    }

    /** Whether it's the whole library, rather than what's around one note. */
    private showsLibrary(data: NetworkData): boolean {
        return this.showsAll || data.origin === undefined;
    }

    private emptyMessage(data: NetworkData): string {
        if (this.showsAll) return "No notes yet.";
        if (!this.showsLibrary(data)) return "No related notes.";
        const names = this.requested.map((name) => (name === "tag" ? "tags" : `a ${name}`));
        return `No notes have ${names.join(" or ")} yet.`;
    }

    /** Frees the WebGL context (browsers allow only a few) and empties the shadow root. */
    private clear(): ShadowRoot {
        for (const observer of this.observers) observer.disconnect();
        this.observers = [];
        this.graph?._destructor();
        this.graph = undefined;
        this.highlighted = null;
        const root = this.shadowRoot ?? this.attachShadow({ mode: "open" });
        const style = document.createElement("style");
        style.textContent = NETWORK_CSS;
        root.replaceChildren(style);
        return root;
    }

    private showStatus(message: string): void {
        const status = document.createElement("div");
        status.className = "status";
        status.setAttribute("role", "status");
        status.textContent = message;
        this.clear().append(status);
    }

    private draw(
        data: NetworkData,
        ForceGraph3D: typeof import("3d-force-graph").default,
        Label: typeof SpriteText,
    ): void {
        const root = this.clear();
        this.data = data;
        this.neighbors = neighborsOf(data);
        this.labeledHubs = new Set(hubsOf(data, this.neighbors).slice(0, MAX_LABELS).map(({ id }) => id));
        this.colorIndex = this.assignColors(data);
        this.readTheme();

        const canvas = document.createElement("div");
        canvas.className = "canvas";
        canvas.setAttribute("aria-hidden", "true");
        root.append(canvas);

        const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
        const { fontFamily } = getComputedStyle(this);
        const graph = new ForceGraph3D(canvas, {
            controlType: "orbit",
            rendererConfig: { antialias: true, alpha: true },
        }) as unknown as Graph;
        this.graph = graph;
        this.createLabel = (node) => {
            const label = new Label(node.title, labelHeight(data.nodes.length), this.textColor);
            label.fontFace = fontFamily;
            label.fontWeight = node.id === data.origin || node.kind ? "600" : "400";
            // Crisp up close.
            label.fontSize = 64;
            label.material.depthWrite = false;
            return label;
        };
        if (this.showsLibrary(data)) graph.d3Force("gather", gather());
        let shown = false;
        let touched = false;
        for (const type of ["pointerdown", "wheel"]) {
            canvas.addEventListener(type, () => (touched = true), { capture: true, passive: true });
        }
        const show = () => {
            if (shown) return;
            shown = true;
            // The notes are moved into place after this tick, and fitting measures them there.
            requestAnimationFrame(() => {
                if (this.graph !== graph) return;
                this.frame(0);
                canvas.classList.add("ready");
            });
        };
        graph
            .width(this.clientWidth)
            .height(this.clientHeight)
            .backgroundColor("rgba(0, 0, 0, 0)")
            .showNavInfo(false)
            .nodeRelSize(NODE_SIZE)
            .nodeVal((node) => this.volume(node))
            .nodeOpacity(1)
            .nodeResolution(24)
            .nodeLabel(() => "")
            .nodeThreeObjectExtend(true)
            .nodeThreeObject((node) => {
                // Without a label, a note is only its dot. `styleLabel` adds it when it's needed.
                if (!this.alwaysLabeled(node)) return null as unknown as Object3D;
                node.label = this.createLabel!(node);
                this.styleLabel(node);
                return node.label;
            })
            .linkOpacity(1)
            .linkDirectionalArrowLength((link) => (link.strategy === "link" ? 3 : 0))
            .linkDirectionalArrowRelPos(1)
            .linkDirectionalParticleWidth(1.5)
            .linkDirectionalParticles((link) => (!calm && this.touches(link) ? 3 : 0))
            .linkDirectionalParticleResolution(12)
            // The same for every link: changing it once the notes are still loses the links' places.
            .linkWidth(0.5)
            .onNodeHover((node) => this.highlight(node?.id ?? null))
            .onNodeClick((node) => this.open(node))
            // Laid out before it's first shown, so it doesn't explode into view.
            .warmupTicks(120)
            .cooldownTicks(calm ? 0 : 60)
            .graphData({
                nodes: data.nodes.map((node) => ({ ...node })),
                links: data.links.map((link) => ({ ...link })),
            })
            .onEngineTick(show)
            .onEngineStop(() => {
                show();
                // Settled: fit again, unless the reader has already moved it.
                if (!touched) this.frame(calm ? 0 : 400);
            });
        this.paint();

        root.append(this.toolbar(calm ? 0 : 300), this.noteList(data));
        if (this.requested.length > 1) root.append(this.legend());
        this.observe(canvas);
    }

    /** By strategy when there are several, otherwise by group or by distance from the origin. */
    private assignColors(data: NetworkData): Map<string, number> {
        if (this.showsAll) return groupsOf(data, this.neighbors);
        if (this.labeledHubs.size) return hubColorsOf(data, this.neighbors);
        if (this.requested.length === 1) return depthsOf(data, this.neighbors);
        const indexes = new Map<string, number>();
        // A note found by several strategies has the color of the first.
        for (const { source, target, strategy } of data.links) {
            for (const id of [target, source]) {
                if (id !== data.origin && !indexes.has(id)) indexes.set(id, this.strategyColor(strategy));
            }
        }
        return indexes;
    }

    /** 0 is the origin's color. */
    private strategyColor(strategy: NetworkStrategyName): number {
        return 1 + NETWORK_STRATEGIES.filter((name) => this.requested.includes(name)).indexOf(strategy);
    }

    private observe(canvas: HTMLElement): void {
        const resize = new ResizeObserver(() => {
            if (this.clientWidth && this.clientHeight) {
                this.graph?.width(this.clientWidth).height(this.clientHeight);
            }
        });
        resize.observe(this);
        // Nothing is rendered while the network is scrolled out of view.
        const visible = new IntersectionObserver(([entry]) => {
            if (entry.isIntersecting) this.graph?.resumeAnimation();
            else this.graph?.pauseAnimation();
        });
        visible.observe(canvas);
        const theme = new MutationObserver(() => this.recolor());
        for (const el of [document.documentElement, document.body]) {
            theme.observe(el, { attributes: true, attributeFilter: ["class", "data-cdrm-theme"] });
        }
        this.observers = [resize, visible, theme];
    }

    private readTheme(): void {
        let theme: Partial<Record<"light" | "dark", string[]>> = {};
        try {
            theme = JSON.parse(this.getAttribute("theme") ?? "{}") ?? {};
        } catch {
            // Drawn in the text color.
        }
        this.textColor = toRgb(getComputedStyle(this).color);
        const probe = document.createElement("span");
        probe.style.display = "none";
        this.shadowRoot!.append(probe);
        const colors = theme[isDark() ? "dark" : "light"] ?? [];
        this.colors = colors.map((color) => toRgb(resolveColor(color, probe)));
        probe.remove();
    }

    private color(index: number): string {
        return this.colors.length ? this.colors[index % this.colors.length] : this.textColor;
    }

    /** Light or dark mode, or the theme, changed. */
    private recolor(): void {
        if (!this.graph) return;
        this.readTheme();
        this.paint();
        this.shadowRoot!.querySelector(".legend")?.replaceWith(this.legend());
    }

    private highlight(id: string | null): void {
        if (this.highlighted === id) return;
        this.highlighted = id;
        this.paint();
    }

    private isDimmed(id: string): boolean {
        return this.highlighted !== null && id !== this.highlighted && !this.neighbors.get(this.highlighted)?.has(id);
    }

    private touches(link: GraphLink): boolean {
        return this.highlighted !== null && [endId(link.source), endId(link.target)].includes(this.highlighted);
    }

    /** A note is 1. A hub grows with the notes it joins. */
    private volume(node: GraphNode): number {
        if (node.kind) {
            return Math.min(LARGEST_HUB_VOLUME, ORIGIN_VOLUME + 2 * Math.sqrt(this.neighbors.get(node.id)?.size ?? 0));
        }
        return node.id === this.data?.origin ? ORIGIN_VOLUME : 1;
    }

    private alwaysLabeled(node: GraphNode): boolean {
        if (!this.data) return false;
        return this.data.nodes.length <= MAX_LABELS || node.id === this.data.origin || this.labeledHubs.has(node.id);
    }

    private styleLabel(node: GraphNode): void {
        if (!this.data) return;
        const dimmed = this.isDimmed(node.id);
        const visible = this.alwaysLabeled(node) || (this.highlighted !== null && !dimmed);
        if (!node.label) {
            // Each label is a canvas, too much memory to give one to every note in a library.
            if (!visible || !node.__threeObj || !this.createLabel) return;
            node.label = this.createLabel(node);
            node.__threeObj.add(node.label);
        }
        node.label.visible = visible;
        // Setting it draws the text again, even in the same color.
        if (node.label.color !== this.textColor) node.label.color = this.textColor;
        node.label.material.opacity = dimmed ? DIMMED : 1;
        // Highlighted labels are large, since the rest are dimmed.
        const height =
            node.kind
                ? HUB_LABEL
                : this.highlighted !== null && !dimmed
                  ? LARGE_LABEL
                  : labelHeight(this.data.nodes.length);
        if (node.label.textHeight !== height) node.label.textHeight = height;
        const radius = NODE_SIZE * Math.cbrt(this.volume(node));
        node.label.position.set(0, -(radius + height * 0.75), 0);
    }

    /** Colors everything for the theme and the highlighted note. New accessors make it redraw. */
    private paint(): void {
        const graph = this.graph;
        if (!graph) return;
        const several = this.requested.length > 1;
        graph
            .nodeColor((node) =>
                withAlpha(this.color(this.colorIndex.get(node.id) ?? 0), this.isDimmed(node.id) ? DIMMED : 1),
            )
            .linkColor((link) => {
                const alpha = this.highlighted === null ? LINK_ALPHA : this.touches(link) ? 0.9 : DIMMED / 2;
                const color = several ? this.color(this.strategyColor(link.strategy)) : this.textColor;
                return withAlpha(color, alpha);
            })
            .linkDirectionalParticles(graph.linkDirectionalParticles());
        for (const node of graph.graphData().nodes) this.styleLabel(node);
    }

    private toolbar(duration: number): HTMLElement {
        const toolbar = document.createElement("div");
        toolbar.className = "toolbar";
        const add = (label: string, icon: string, action: () => void) => {
            const button = document.createElement("button");
            button.type = "button";
            button.title = label;
            button.setAttribute("aria-label", label);
            button.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${icon}"/></svg>`;
            button.addEventListener("click", action);
            toolbar.append(button);
        };
        add("Zoom in", ICONS.in, () => this.zoom(0.7, duration));
        add("Zoom out", ICONS.out, () => this.zoom(1 / 0.7, duration));
        add("Fit to view", ICONS.fit, () => this.graph?.zoomToFit(duration, FIT_PADDING));
        return toolbar;
    }

    /** Fits the network in view, then moves in or out by the `zoom` attribute. */
    private frame(duration: number): void {
        const graph = this.graph;
        if (!graph) return;
        const zoom = parseZoom(this.getAttribute("zoom"));
        if (zoom === 1) {
            graph.zoomToFit(duration, FIT_PADDING);
            return;
        }
        const target = () => ({ ...(graph.controls() as { target: Point }).target });
        const before = { position: graph.cameraPosition(), target: target() };
        graph.zoomToFit(0, FIT_PADDING);
        const fitted = { position: graph.cameraPosition(), target: target() };
        // The middle of the network can be empty, so up close it looks at the origin.
        const origin = graph.graphData().nodes.find((node) => node.id === this.data?.origin);
        const center = zoom > 1 && origin ? origin : fitted.target;
        const lookAt = { x: center.x ?? 0, y: center.y ?? 0, z: center.z ?? 0 };
        const along = (axis: keyof Point) =>
            lookAt[axis] + (fitted.position[axis] - fitted.target[axis]) / zoom;
        if (duration) graph.cameraPosition(before.position, before.target, 0);
        graph.cameraPosition({ x: along("x"), y: along("y"), z: along("z") }, lookAt, duration);
    }

    /** Moves the camera to `scale` times its distance from what it's looking at. */
    private zoom(scale: number, duration: number): void {
        if (!this.graph) return;
        const { target } = this.graph.controls() as { target: Point };
        const from = this.graph.cameraPosition();
        const along = (axis: keyof Point) => target[axis] + (from[axis] - target[axis]) * scale;
        this.graph.cameraPosition(
            { x: along("x"), y: along("y"), z: along("z") },
            { x: target.x, y: target.y, z: target.z },
            duration,
        );
    }

    private legend(): HTMLElement {
        const legend = document.createElement("ul");
        legend.className = "legend";
        for (const strategy of NETWORK_STRATEGIES.filter((name) => this.requested.includes(name))) {
            const item = document.createElement("li");
            const dot = document.createElement("i");
            dot.style.background = this.color(this.strategyColor(strategy));
            item.append(dot, STRATEGY_LABELS[strategy]);
            legend.append(item);
        }
        return legend;
    }

    /** The notes as buttons, for the keyboard and screen readers: the canvas has neither. */
    private noteList(data: NetworkData): HTMLElement {
        const list = document.createElement("div");
        list.className = "notes";
        list.setAttribute("role", "group");
        list.setAttribute("aria-label", "Notes in this network");
        for (const node of data.nodes) {
            const button = document.createElement("button");
            button.type = "button";
            button.textContent = node.title;
            button.addEventListener("focus", () => this.highlight(node.id));
            button.addEventListener("blur", () => this.highlight(null));
            button.addEventListener("click", () => this.open(node));
            list.append(button);
        }
        return list;
    }

    private open({ id, title, kind }: NetworkNode): void {
        if (kind) {
            window.dispatchEvent(new CustomEvent(NETWORK_GROUP_CLICK, { detail: { kind, title } }));
            return;
        }
        window.dispatchEvent(
            new CustomEvent(ConundrumWebEvents.NoteLinkClick, { detail: { noteId: id, domId: null } }),
        );
    }
}

declare global {
    interface WindowEventMap {
        [NETWORK_GROUP_CLICK]: CustomEvent<NetworkGroupClickDetail>;
    }
    interface HTMLElementTagNameMap {
        "cdrm-network": ConundrumNetwork;
    }
}
