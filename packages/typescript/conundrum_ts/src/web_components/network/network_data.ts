/** The data `<cdrm-network>` reads. The contract is "Network" in `docs/provider_api.md`. */

export const NETWORK_STRATEGIES = ["link", "topic", "subject", "bib-entry", "tag"] as const;
export type NetworkStrategyName = (typeof NETWORK_STRATEGIES)[number];

/** Every note and every link, whatever the origin. Always on its own; its links are `link` links. */
export const ALL_NOTES = "all";
/** What the `strategies` attribute can ask for. */
export type RequestedStrategy = NetworkStrategyName | typeof ALL_NOTES;

export const STRATEGY_LABELS: Record<NetworkStrategyName, string> = {
    link: "Links",
    topic: "Topic",
    subject: "Subject",
    "bib-entry": "Bibliography",
    tag: "Tags",
};

/** What a hub can stand for: a tag, topic or subject that notes share. */
export type NetworkHubKind = "tag" | "topic" | "subject";

export interface NetworkNode {
    /** What the host opens when the note is clicked. Unique in the network. */
    id: string;
    title: string;
    /** Set on a hub: not a note, but the tag, topic or subject joining the notes linked to it. */
    kind?: NetworkHubKind;
}

export interface NetworkLink {
    /** Node ids. */
    source: string;
    target: string;
    strategy: NetworkStrategyName;
}

export interface NetworkData {
    /** The id of the node the network starts from. A network of every note may not have one. */
    origin?: string;
    nodes: NetworkNode[];
    links: NetworkLink[];
}

/**
 * The `strategies` attribute: names separated by spaces or commas. `link` when there are none.
 * `all` includes everything `link` finds, so nothing is combined with it.
 */
export function parseStrategies(value: string | null): RequestedStrategy[] {
    const names = new Set((value ?? "").split(/[\s,]+/));
    if (names.has(ALL_NOTES)) return [ALL_NOTES];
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
/** The height of a hub's label, large enough to read from the far side of the network. */
export const HUB_LABEL = 11;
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
export function networkUrl(href: string, strategies: RequestedStrategy[]): string {
    const query = strategies.map((name) => `strategy=${name}`).join("&");
    return `${href}${href.includes("?") ? "&" : "?"}${query}`;
}

export async function loadNetwork(
    href: string,
    strategies: RequestedStrategy[],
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
    const depths = new Map<string, number>();
    if (data.origin === undefined) return depths;
    depths.set(data.origin, 0);
    // A Map iterates over entries added while iterating, so this walks outward from the origin.
    for (const [id, depth] of depths) {
        for (const next of neighbors.get(id) ?? []) {
            if (!depths.has(next)) depths.set(next, depth + 1);
        }
    }
    return depths;
}

/**
 * The group of connected notes each node is in, in either direction. The largest is 1, then 2, and
 * so on. Nodes without links aren't in a group.
 */
export function groupsOf(data: NetworkData, neighbors: Map<string, Set<string>>): Map<string, number> {
    const seen = new Set<string>();
    const groups: Set<string>[] = [];
    for (const { id } of data.nodes) {
        if (seen.has(id) || !neighbors.get(id)?.size) continue;
        // A Set iterates over entries added while iterating, so this walks the whole group.
        const group = new Set([id]);
        for (const member of group) {
            seen.add(member);
            for (const next of neighbors.get(member) ?? []) group.add(next);
        }
        groups.push(group);
    }
    groups.sort((a, b) => b.size - a.size);
    return new Map(groups.flatMap((group, i) => [...group].map((id) => [id, i + 1] as const)));
}

/** The hubs, those joining the most notes first. */
export function hubsOf(data: NetworkData, neighbors: Map<string, Set<string>>): NetworkNode[] {
    const size = ({ id }: NetworkNode) => neighbors.get(id)?.size ?? 0;
    return data.nodes.filter((node) => node.kind).sort((a, b) => size(b) - size(a));
}

/** Each hub has its own color, from 1, and each note has the color of the first hub it's linked to. */
export function hubColorsOf(data: NetworkData, neighbors: Map<string, Set<string>>): Map<string, number> {
    const indexes = new Map(hubsOf(data, neighbors).map(({ id }, i) => [id, i + 1] as const));
    for (const { source, target } of data.links) {
        const color = indexes.get(target);
        if (color !== undefined && !indexes.has(source)) indexes.set(source, color);
    }
    return indexes;
}

interface MovingNode {
    x?: number;
    y?: number;
    z?: number;
    vx?: number;
    vy?: number;
    vz?: number;
}

/**
 * A force that pulls every note gently toward the middle. Notes push each other away, so without
 * it the ones with no links to hold them drift off, and fitting them all makes the rest tiny.
 */
export function gather(strength = 0.08) {
    let nodes: MovingNode[] = [];
    const force = (alpha: number) => {
        const pull = strength * alpha;
        for (const node of nodes) {
            node.vx = (node.vx ?? 0) - (node.x ?? 0) * pull;
            node.vy = (node.vy ?? 0) - (node.y ?? 0) * pull;
            node.vz = (node.vz ?? 0) - (node.z ?? 0) * pull;
        }
    };
    return Object.assign(force, {
        initialize: (next: MovingNode[]) => {
            nodes = next;
        },
    });
}
