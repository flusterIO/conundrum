/** The data `<cdrm-network>` reads. The contract is "Network" in `docs/provider_api.md`. */

export const NETWORK_STRATEGIES = ["link", "topic", "subject", "bib-entry", "tag"] as const;
export type NetworkStrategyName = (typeof NETWORK_STRATEGIES)[number];

export const STRATEGY_LABELS: Record<NetworkStrategyName, string> = {
    link: "Links",
    topic: "Topic",
    subject: "Subject",
    "bib-entry": "Bibliography",
    tag: "Tags",
};

export interface NetworkNode {
    /** What the host opens when the note is clicked. Unique in the network. */
    id: string;
    title: string;
}

export interface NetworkLink {
    /** Node ids. */
    source: string;
    target: string;
    strategy: NetworkStrategyName;
}

export interface NetworkData {
    /** The id of the node the network starts from. */
    origin: string;
    nodes: NetworkNode[];
    links: NetworkLink[];
}

/** The `strategies` attribute: names separated by spaces or commas. `link` when there are none. */
export function parseStrategies(value: string | null): NetworkStrategyName[] {
    const names = new Set((value ?? "").split(/[\s,]+/));
    const found = NETWORK_STRATEGIES.filter((name) => names.has(name));
    return found.length ? found : ["link"];
}

export const MIN_ZOOM = 0.1;
export const MAX_ZOOM = 10;

/** The `zoom` attribute. 1, the whole network, when it's missing or isn't a positive number. */
export function parseZoom(value: string | null): number {
    const zoom = Number(value ?? 1);
    if (!Number.isFinite(zoom) || zoom <= 0) return 1;
    return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
}

/** With more notes than this, only the origin and the highlighted notes have labels. */
export const MAX_LABELS = 60;
/** The height of a highlighted label. A note's dot is 8 across. */
export const LARGE_LABEL = 6;
const SMALL_NETWORK = 10;
const SMALL_NETWORK_LABEL = 4.5;
const SMALLEST_LABEL = 2.75;

/** The height of the labels that always show: the more of them there are, the smaller. */
export function labelHeight(noteCount: number): number {
    // Only the origin's label shows, so there's nothing for it to cover.
    if (noteCount > MAX_LABELS) return LARGE_LABEL;
    const crowding = Math.max(0, noteCount - SMALL_NETWORK) / (MAX_LABELS - SMALL_NETWORK);
    return SMALL_NETWORK_LABEL - (SMALL_NETWORK_LABEL - SMALLEST_LABEL) * Math.sqrt(crowding);
}

/** `href` with one `strategy` parameter for each strategy. */
export function networkUrl(href: string, strategies: NetworkStrategyName[]): string {
    const query = strategies.map((name) => `strategy=${name}`).join("&");
    return `${href}${href.includes("?") ? "&" : "?"}${query}`;
}

export async function loadNetwork(
    href: string,
    strategies: NetworkStrategyName[],
    signal: AbortSignal,
): Promise<NetworkData> {
    const response = await fetch(networkUrl(href, strategies), { signal });
    if (!response.ok) {
        throw new Error(
            response.status === 404
                ? "This note couldn't be found."
                : `The network couldn't be loaded (${response.status}).`,
        );
    }
    const data = (await response.json()) as NetworkData;
    // The simulation throws on a link to a node that isn't there.
    const ids = new Set(data.nodes.map((node) => node.id));
    return {
        ...data,
        links: data.links.filter((link) => ids.has(link.source) && ids.has(link.target)),
    };
}

/** Each node's neighbors, in either direction. */
export function neighborsOf(data: NetworkData): Map<string, Set<string>> {
    const neighbors = new Map(data.nodes.map((node) => [node.id, new Set<string>()]));
    for (const { source, target } of data.links) {
        neighbors.get(source)?.add(target);
        neighbors.get(target)?.add(source);
    }
    return neighbors;
}

/** How many links away from the origin each node is. */
export function depthsOf(data: NetworkData, neighbors: Map<string, Set<string>>): Map<string, number> {
    const depths = new Map([[data.origin, 0]]);
    // A Map iterates over entries added while iterating, so this walks outward from the origin.
    for (const [id, depth] of depths) {
        for (const next of neighbors.get(id) ?? []) {
            if (!depths.has(next)) depths.set(next, depth + 1);
        }
    }
    return depths;
}
