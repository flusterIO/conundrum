/**
 * A stand-in for the app: answers `mock-asset://network/[<note>]?strategy=…` from the notes below.
 * `buildNetwork` is also the reference for what a real host does (`docs/provider_api.md`).
 */
import type {
    NetworkData,
    NetworkHubKind,
    NetworkLink,
    NetworkStrategyName,
    RequestedStrategy,
} from "../src/web_components/network/network_data";

interface MockNote {
    id: string;
    title: string;
    links?: string[];
    topic?: string;
    subject?: string;
    bibEntries?: string[];
    tags?: string[];
}

export const NOTES: MockNote[] = [
    { id: "newton", title: "Newton's laws", links: ["forces", "momentum"], topic: "Mechanics", subject: "Physics", bibEntries: ["principia"], tags: ["core"] },
    { id: "forces", title: "Forces", links: ["friction", "gravity"], topic: "Mechanics", subject: "Physics", tags: ["core"] },
    { id: "momentum", title: "Momentum", links: ["collisions", "newton"], topic: "Mechanics", subject: "Physics" },
    { id: "friction", title: "Friction", topic: "Mechanics", subject: "Physics" },
    { id: "gravity", title: "Gravity", links: ["orbits"], topic: "Gravitation", subject: "Physics", bibEntries: ["principia"] },
    { id: "orbits", title: "Orbits", topic: "Gravitation", subject: "Physics", bibEntries: ["principia"], tags: ["astronomy"] },
    { id: "collisions", title: "Collisions", subject: "Physics" },
    { id: "calculus", title: "Calculus", links: ["limits"], subject: "Math", bibEntries: ["principia"], tags: ["core"] },
    { id: "limits", title: "Limits", subject: "Math" },
    { id: "loner", title: "A note with nothing" },
    // A big network: every note links to the next three.
    ...Array.from({ length: 120 }, (_, i) => ({
        id: `big-${i}`,
        title: `Big network ${i}`,
        links: [1, 2, 3].map((n) => `big-${i * 3 + n}`),
    })),
];

const shares = (a: string[] = [], b: string[] = []) => a.some((value) => b.includes(value));

const RELATED: Record<Exclude<NetworkStrategyName, "link">, (a: MockNote, b: MockNote) => boolean> = {
    topic: (a, b) => a.topic !== undefined && a.topic === b.topic,
    subject: (a, b) => a.subject !== undefined && a.subject === b.subject,
    "bib-entry": (a, b) => shares(a.bibEntries, b.bibEntries),
    tag: (a, b) => shares(a.tags, b.tags),
};

/** Every note with a tag, topic or subject, linked to a hub for each one it has. */
function buildHubs(kinds: NetworkHubKind[]): NetworkData {
    const notes = new Map<string, NetworkData["nodes"][number]>();
    const hubs = new Map<string, NetworkData["nodes"][number]>();
    const links: NetworkLink[] = [];
    for (const kind of kinds) {
        for (const note of NOTES) {
            const names = kind === "tag" ? (note.tags ?? []) : [note[kind]].filter((name) => name !== undefined);
            for (const title of names) {
                const id = `${kind}:${title}`;
                hubs.set(id, { id, title, kind });
                notes.set(note.id, { id: note.id, title: note.title });
                links.push({ source: note.id, target: id, strategy: kind });
            }
        }
    }
    return { nodes: [...notes.values(), ...hubs.values()], links };
}

export function buildNetwork(originId: string, strategies: RequestedStrategy[]): NetworkData | null {
    const byId = new Map(NOTES.map((note) => [note.id, note]));
    const origin = byId.get(originId);
    if (strategies.includes("all")) {
        // The origin is optional, but one that's named has to exist.
        if (originId && !origin) return null;
        return {
            origin: origin?.id,
            nodes: NOTES.map(({ id, title }) => ({ id, title })),
            links: NOTES.flatMap(({ id: source, links = [] }) =>
                [...new Set(links)]
                    .filter((target) => target !== source && byId.has(target))
                    .map((target) => ({ source, target, strategy: "link" as const })),
            ),
        };
    }
    const kinds = strategies.filter((name): name is NetworkHubKind => ["tag", "topic", "subject"].includes(name));
    if (!originId && kinds.length) return buildHubs(kinds);
    if (!origin) return null;
    const found = new Set([origin.id]);
    const links: NetworkLink[] = [];
    for (const strategy of strategies) {
        if (strategy === "link") {
            // Breadth first. `seen` keeps notes that link to each other from looping forever.
            const seen = new Set([origin.id]);
            for (const source of seen) {
                for (const target of byId.get(source)?.links ?? []) {
                    if (!byId.has(target)) continue;
                    links.push({ source, target, strategy });
                    seen.add(target);
                    found.add(target);
                }
            }
        } else if (strategy !== "all") {
            for (const note of NOTES) {
                if (note !== origin && RELATED[strategy](origin, note)) {
                    links.push({ source: origin.id, target: note.id, strategy });
                    found.add(note.id);
                }
            }
        }
    }
    const nodes = [...found].map((id) => ({ id, title: byId.get(id)!.title }));
    return { origin: origin.id, nodes, links };
}

export const MOCK_BASE = "mock-asset://network/";

export function installMockHost(): void {
    const realFetch = window.fetch.bind(window);
    window.fetch = async (input, init) => {
        const url = input instanceof Request ? input.url : String(input);
        if (!url.startsWith(MOCK_BASE)) return realFetch(input, init);
        const [id, query] = url.slice(MOCK_BASE.length).split("?");
        const strategies = new URLSearchParams(query).getAll("strategy") as RequestedStrategy[];
        const data = buildNetwork(decodeURIComponent(id), strategies);
        return data ? Response.json(data) : new Response(null, { status: 404 });
    };
}
