/** Rune-based reactive state for the timeline canvas. */

import {
	canvasLoad,
	canvasLoadMessages,
	updateDocumentPosition,
	moveDocumentToThread,
	type CanvasDocDto,
	type ThreadDto,
	type RelationshipDto,
	type MilestoneDto,
	type CanvasMessageDto
} from '$lib/api/commands';

export interface Camera {
	panX: number;
	panY: number;
	zoom: number;
}

export interface PositionedMessage extends CanvasMessageDto {
	x: number;
	y: number;
}

export interface TimelineScale {
	minDate: number; // ms — earliest modified_at minus padding
	maxDate: number; // ms — max(now, latest modified_at) plus padding
	pxPerMs: number; // pixels per millisecond
	originX: number; // pixel offset of minDate (= LABEL_MARGIN)
	nowX: number; // pixel X of "Now" line
}

export interface CanvasState {
	documents: CanvasDocDto[];
	threads: ThreadDto[];
	relationships: RelationshipDto[];
	milestones: MilestoneDto[];
	messages: PositionedMessage[];
	camera: Camera;
	hoveredCardId: string | null;
	selectedCardId: string | null;
	draggingCardId: string | null;
	/** Front id of the deck currently fanned open (lifted overlay), or null. */
	expandedFrontId: string | null;
	loaded: boolean;
	loadError: string | null;
	timelineScale: TimelineScale | null;
}

const ZOOM_MIN = 0.02;
const ZOOM_MAX = 20.0;
export const CARD_W = 200;
export const CARD_H = 80;
export const LANE_HEIGHT = 120;
export const MSG_RADIUS = 30;
/** Past this zoom factor, cards and message circles stop growing visually
 *  so they don't take over the viewport. The time axis continues to
 *  compress beyond this so users can still reach hour / minute intervals. */
export const MAX_VISUAL_ZOOM = 1.5;

/** Left margin reserved for thread labels. */
const LABEL_MARGIN = 200;
/** Pixels per day at zoom = 1. */
const PX_PER_DAY = 120;
/** One day in milliseconds. */
const MS_PER_DAY = 86_400_000;

/** Reactive canvas state — $state() creates a deep Proxy for fine-grained tracking. */
export const canvas: CanvasState = $state({
	documents: [],
	threads: [],
	relationships: [],
	milestones: [],
	messages: [],
	camera: { panX: 0, panY: 0, zoom: 1 },
	hoveredCardId: null,
	selectedCardId: null,
	draggingCardId: null,
	expandedFrontId: null,
	loaded: false,
	loadError: null,
	timelineScale: null
});

/** Fan a deck open into the lifted overlay (keyed by its front card id). */
export function expandDeck(frontId: string) {
	canvas.expandedFrontId = frontId;
}

/** Collapse the fanned deck back into a stack. */
export function collapseDeck() {
	canvas.expandedFrontId = null;
}

/** Interval handle for periodic "Now" line updates. */
let nowTimer: ReturnType<typeof setInterval> | null = null;

/** Load canvas data from backend. */
export async function load() {
	try {
		const data = await canvasLoad();
		const docs = timelineLayout(data.documents, data.threads);
		canvas.documents = docs;
		canvas.threads = data.threads;
		followCurrentLane(); // C-HOST AT8: the phone's lane, by its id
		canvas.relationships = data.relationships;
		canvas.milestones = data.milestones;
		canvas.messages = []; // loaded separately via viewport-scoped requestMessagesForViewport()
		canvas.loaded = true;
		canvas.loadError = null;
		home(); // triggers $effect → requestMessagesForViewport()
		startNowTimer();
	} catch (e) {
		console.error('Failed to load canvas:', e);
		canvas.loadError = "The documents couldn't be loaded.";
		canvas.loaded = true;
	}
}

/** Refresh canvas data (re-fetch). */
export async function refresh() {
	if (!canvas.loaded) return;
	try {
		const data = await canvasLoad();
		const docs = timelineLayout(data.documents, data.threads);
		canvas.documents = docs;
		canvas.threads = data.threads;
		followCurrentLane(); // C-HOST AT8: the phone's lane, by its id
		canvas.relationships = data.relationships;
		canvas.milestones = data.milestones;
		// Messages will be refreshed by the viewport $effect
		requestMessagesForViewport();
	} catch (e) {
		console.error('Failed to refresh canvas:', e);
	}
}

/** Pan the camera by a delta. */
export function panBy(dx: number, dy: number) {
	canvas.camera.panX += dx;
	canvas.camera.panY += dy;
}

/** Zoom at a specific screen point. */
export function zoomAt(screenX: number, screenY: number, delta: number) {
	const oldZoom = canvas.camera.zoom;
	const factor = delta > 0 ? 0.9 : 1.1;
	const newZoom = Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, oldZoom * factor));
	const ratio = newZoom / oldZoom;
	canvas.camera.panX = screenX - ratio * (screenX - canvas.camera.panX);
	canvas.camera.panY = screenY - ratio * (screenY - canvas.camera.panY);
	canvas.camera.zoom = newZoom;
}

/** Jump camera to center on "Now" with a readable zoom level. */
export function home() {
	const scale = canvas.timelineScale;
	const vw = typeof window !== 'undefined' ? window.innerWidth : 1200;
	const vh = typeof window !== 'undefined' ? window.innerHeight - 44 : 700;

	if (!scale || canvas.documents.length === 0) {
		canvas.camera.panX = vw / 2;
		canvas.camera.panY = 0;
		canvas.camera.zoom = 1;
		return;
	}

	const totalHeight = canvas.threads.length * LANE_HEIGHT;
	// Zoom: fit all lanes vertically, clamp to 0.6 minimum so titles are readable
	const zoom = Math.min(1, Math.max(0.6, vh / (totalHeight + 100)));
	// Center horizontally on "Now" line
	canvas.camera.panX = vw / 2 - scale.nowX * zoom;
	// Center vertically on all lanes
	canvas.camera.panY = (vh - totalHeight * zoom) / 2;
	canvas.camera.zoom = zoom;
}

/** Move a card vertically (X stays locked to timeline). */
export function moveCard(id: string, _x: number, y: number) {
	const doc = canvas.documents.find((d) => d.id === id);
	if (doc) {
		doc.spatial_y = y;
	}
}

/** Select a card. */
export function selectCard(id: string | null) {
	canvas.selectedCardId = id;
}

/** Hover a card. */
export function hoverCard(id: string | null) {
	canvas.hoveredCardId = id;
}

/** Set dragging state. */
export function setDragging(id: string | null) {
	canvas.draggingCardId = id;
}

/** Snap a card to the closest lane center after a drag ends. Updates thread if changed. */
export function snapToLane(id: string) {
	const doc = canvas.documents.find((d) => d.id === id);
	if (!doc || canvas.threads.length === 0) return;

	const cardCenterY = doc.spatial_y + CARD_H / 2;
	let closestIdx = 0;
	let closestDist = Infinity;
	for (let i = 0; i < canvas.threads.length; i++) {
		const laneCenterY = i * LANE_HEIGHT + LANE_HEIGHT / 2;
		const dist = Math.abs(cardCenterY - laneCenterY);
		if (dist < closestDist) {
			closestDist = dist;
			closestIdx = i;
		}
	}

	const snappedY = closestIdx * LANE_HEIGHT + (LANE_HEIGHT - CARD_H) / 2;
	doc.spatial_y = snappedY;

	const newThread = canvas.threads[closestIdx];
	if (newThread && doc.thread_id !== newThread.id) {
		doc.thread_id = newThread.id;
		moveDocumentToThread(doc.id, newThread.id).catch((e) =>
			console.error('Failed to move document to thread:', e)
		);
	}

	updateDocumentPosition(id, doc.spatial_x, snappedY).catch((e) =>
		console.error('Failed to save position:', e)
	);
}

/** Navigate to and select a document by ID. */
export function navigateToDoc(id: string) {
	const doc = canvas.documents.find((d) => d.id === id);
	if (!doc) return;
	const vw = typeof window !== 'undefined' ? window.innerWidth : 1200;
	const vh = typeof window !== 'undefined' ? window.innerHeight - 44 : 700;
	canvas.camera.panX = vw / 2 - doc.spatial_x * canvas.camera.zoom;
	canvas.camera.panY = vh / 2 - doc.spatial_y * canvas.camera.zoom;
	canvas.selectedCardId = id;
}

// ---------------------------------------------------------------------------
// Viewport culling
// ---------------------------------------------------------------------------

/** World-space padding to avoid card pop-in at viewport edges. */
const VIEWPORT_PAD = 300;

/** Compute viewport bounds in world-space coordinates. */
export function computeViewport() {
	const vw = typeof window !== 'undefined' ? window.innerWidth : 1200;
	const vh = typeof window !== 'undefined' ? window.innerHeight - 44 : 800;
	const { panX, panY, zoom } = canvas.camera;
	return {
		left: -panX / zoom - VIEWPORT_PAD,
		right: (-panX + vw) / zoom + VIEWPORT_PAD,
		top: -panY / zoom - VIEWPORT_PAD,
		bottom: (-panY + vh) / zoom + VIEWPORT_PAD
	};
}

/** Return only the documents whose bounding box intersects the current viewport.
 *  At zoom < 0.15 (heatmap mode), returns empty — no DOM cards are rendered. */
export function getVisibleDocuments(): CanvasDocDto[] {
	if (canvas.camera.zoom < 0.15) return [];
	const vp = computeViewport();
	return canvas.documents.filter(
		(d) =>
			d.spatial_x + CARD_W >= vp.left &&
			d.spatial_x <= vp.right &&
			d.spatial_y + CARD_H >= vp.top &&
			d.spatial_y <= vp.bottom
	);
}

// ---------------------------------------------------------------------------
// Timeline layout
// ---------------------------------------------------------------------------

/** Compute the timeline scale from a set of document dates. */
function computeScale(docs: CanvasDocDto[]): TimelineScale {
	const now = Date.now();

	if (docs.length === 0) {
		// Empty canvas — center on "now" with a 7-day window
		const minDate = now - 3 * MS_PER_DAY;
		const maxDate = now + 3 * MS_PER_DAY;
		const pxPerMs = PX_PER_DAY / MS_PER_DAY;
		return {
			minDate,
			maxDate,
			pxPerMs,
			originX: LABEL_MARGIN,
			nowX: LABEL_MARGIN + (now - minDate) * pxPerMs
		};
	}

	let earliest = now;
	let latest = now;
	for (const d of docs) {
		const t = new Date(d.modified_at).getTime();
		if (t < earliest) earliest = t;
		if (t > latest) latest = t;
	}

	// Add 1-day padding on each side
	const minDate = earliest - MS_PER_DAY;
	const maxDate = Math.max(latest, now) + MS_PER_DAY;
	const pxPerMs = PX_PER_DAY / MS_PER_DAY;

	return {
		minDate,
		maxDate,
		pxPerMs,
		originX: LABEL_MARGIN,
		nowX: LABEL_MARGIN + (now - minDate) * pxPerMs
	};
}

/** Position documents at their TRUE timeline position — X = real time, Y = lane
 *  center. No cascade is baked in: same-time overlap is handled at render time by
 *  the zoom-reactive deck pass (see computeDeckRoles), so zooming can dissolve a
 *  pile back into individual cards. */
function timelineLayout(docs: CanvasDocDto[], threads: ThreadDto[]): CanvasDocDto[] {
	const scale = computeScale(docs);
	canvas.timelineScale = scale;

	const threadOrder = new Map<string, number>();
	threads.forEach((t, i) => threadOrder.set(t.id, i));

	return docs.map((d) => {
		const laneIdx = threadOrder.get(d.thread_id) ?? 0;
		const t = new Date(d.modified_at).getTime();
		return {
			...d,
			spatial_x: scale.originX + (t - scale.minDate) * scale.pxPerMs,
			spatial_y: laneIdx * LANE_HEIGHT + (LANE_HEIGHT - CARD_H) / 2
		};
	});
}

// ---------------------------------------------------------------------------
// Deck layout (zoom-reactive, screen-space) — containment + count, no spill
// ---------------------------------------------------------------------------

/** Screen-px offset each peeking card is nudged up-left behind the front card. */
export const DECK_PEEK = 5;
/** Front card + up to (DECK_VISIBLE − 1) peeks are drawn; the rest hide behind
 *  the count badge. Bounded so the up-left fan never leaves the lane's top
 *  margin: (DECK_VISIBLE − 1) * DECK_PEEK ≤ (LANE_HEIGHT − CARD_H) / 2. */
export const DECK_VISIBLE = 4;

export interface DeckRole {
	/** Total cards in this deck (what the badge shows). */
	count: number;
	/** 0 = front (fully visible, at true position); 1.. = peeks behind it. */
	peekIndex: number;
	isFront: boolean;
	/** peekIndex ≥ DECK_VISIBLE → not rendered (behind the badge). */
	hidden: boolean;
	/** id of this deck's front card — the key used to expand/collapse the deck. */
	frontId: string;
}

/**
 * Zoom-reactive, screen-space decking. Within a lane, cards whose on-screen X
 * gap is under CARD_W collapse into a deck: the most-recent card is the front
 * (kept at its true position), older cards peek up-left behind it, and overflow
 * is hidden behind a total-count badge. The grouping threshold is CARD_W / zoom
 * world px (== CARD_W screen px), so as zoom rises the threshold shrinks and
 * decks dissolve into individual cards — down to cards sharing an identical
 * timestamp, which stay decked at any zoom.
 *
 * Pure (no rune/store access) so it is unit-testable and can be $derived from
 * (documents, camera.zoom) at the call site.
 */
export function computeDeckRoles(docs: CanvasDocDto[], zoom: number): Map<string, DeckRole> {
	const roles = new Map<string, DeckRole>();
	// world gap that projects to exactly CARD_W screen px at this zoom
	const threshold = CARD_W / Math.max(zoom, 1e-6);

	// Group by lane. Same thread_id == same lane (matches timelineLayout's
	// lane assignment, including the shared fallback lane for unfiled docs).
	const byLane = new Map<string, CanvasDocDto[]>();
	for (const d of docs) {
		const list = byLane.get(d.thread_id) || [];
		list.push(d);
		byLane.set(d.thread_id, list);
	}

	for (const list of byLane.values()) {
		list.sort((a, b) => a.spatial_x - b.spatial_x);
		let i = 0;
		while (i < list.length) {
			// A deck spans [anchorX, anchorX + threshold): the run of cards whose
			// screen-X sits within one card-width of the deck's oldest card.
			const anchorX = list[i].spatial_x;
			let j = i + 1;
			while (j < list.length && list[j].spatial_x - anchorX < threshold) j++;
			const count = j - i;
			const frontId = list[j - 1].id; // max x = most recent = front
			for (let k = i; k < j; k++) {
				// Ascending by x, so the LAST card (max x, most recent) is the front.
				const peekIndex = j - 1 - k;
				roles.set(list[k].id, {
					count,
					peekIndex,
					isFront: peekIndex === 0,
					hidden: peekIndex >= DECK_VISIBLE,
					frontId
				});
			}
			i = j;
		}
	}

	return roles;
}

/** Position messages on the timeline by sent_at. */
function layoutMessages(
	msgs: CanvasMessageDto[],
	threads: ThreadDto[]
): PositionedMessage[] {
	const scale = canvas.timelineScale;
	if (!scale || msgs.length === 0) return [];

	const threadOrder = new Map<string, number>();
	threads.forEach((t, i) => threadOrder.set(t.id, i));

	return msgs.map((m) => {
		const t = new Date(m.sent_at).getTime();
		const x = scale.originX + (t - scale.minDate) * scale.pxPerMs;
		const laneIdx = threadOrder.get(m.thread_id) ?? 0;
		const y = laneIdx * LANE_HEIGHT + LANE_HEIGHT / 2;
		return { ...m, x, y };
	});
}

/** Start periodic "Now" line refresh (every 10 minutes). */
function startNowTimer() {
	if (nowTimer) clearInterval(nowTimer);
	nowTimer = setInterval(() => {
		if (canvas.timelineScale) {
			const { minDate, pxPerMs, originX } = canvas.timelineScale;
			canvas.timelineScale.nowX = originX + (Date.now() - minDate) * pxPerMs;
		}
	}, 600_000);
}

/** Stop the "Now" line refresh timer. Call on unmount to prevent leaks. */
export function stopNowTimer() {
	if (nowTimer) {
		clearInterval(nowTimer);
		nowTimer = null;
	}
}

// ---------------------------------------------------------------------------
// Viewport-scoped message loading
// ---------------------------------------------------------------------------

let messageDebounce: ReturnType<typeof setTimeout> | null = null;

/** Request messages for the current viewport time range (debounced 200ms). */
export function requestMessagesForViewport() {
	if (messageDebounce) clearTimeout(messageDebounce);
	messageDebounce = setTimeout(async () => {
		const vp = computeViewport();
		const scale = canvas.timelineScale;
		if (!scale) return;
		// Convert world X → time
		const tMinMs = scale.minDate + (vp.left - scale.originX) / scale.pxPerMs;
		const tMaxMs = scale.minDate + (vp.right - scale.originX) / scale.pxPerMs;
		const tMin = new Date(tMinMs).toISOString();
		const tMax = new Date(tMaxMs).toISOString();
		try {
			const msgs = await canvasLoadMessages(tMin, tMax);
			canvas.messages = layoutMessages(msgs, canvas.threads);
		} catch (e) {
			console.error('Failed to load viewport messages:', e);
		}
	}, 200);
}

// ---------------------------------------------------------------------------
// Mobile canvas state
//
// Separate from the desktop `canvas` store because mobile re-orients the
// world (Y = time, X = lane) and renders a single lane per screen with
// horizontal swipe to change lanes. The desktop pan/zoom model doesn't apply.
// ---------------------------------------------------------------------------

/** Pixels per day at zoom = 1 in mobile mode. Bigger than desktop because
 *  mobile typically scrolls slower per finger movement. */
export const MOBILE_PX_PER_DAY = 100;

/** Pinch-zoom bounds expressed as px-per-millisecond. The default value is
 *  MOBILE_PX_PER_DAY / MS_PER_DAY ≈ 1.16e-6. */
export const MIN_MOBILE_PX_PER_MS = 5 / MS_PER_DAY; // 5 px/day — extreme zoom-out (≈ year/screen)
export const MAX_MOBILE_PX_PER_MS = 2000 / MS_PER_DAY; // 2000 px/day — minute-scale

/** Below this px/ms the per-lane card view becomes too cramped to read.
 *  MobileCanvas pivots to an all-lanes density strip showing day-bucket
 *  activity across every thread, giving a workspace-wide overview. Tap a
 *  column to drill into that lane (resets pxPerMs to the default). */
export const LOD_THRESHOLD_PX_PER_MS = 30 / MS_PER_DAY; // 30 px/day

export interface MobileCanvasState {
	/** Index into mobileLanes() for the centered lane, as drawn now. */
	currentLaneIndex: number;
	/** C-HOST AT8: the id of the lane the person is on (a thread id, or
	 *  FALLBACK_LANE_ID), set with the index by `setLaneIndex`. What acts on
	 *  "the current lane" goes by this id, never by the index, which a reload
	 *  can make point at another thread. `null` until a lane is picked. */
	currentLaneId: string | null;
	/** Pixels per millisecond on the time (Y) axis. Adjusted by pinch zoom. */
	pxPerMs: number;
}

export const mobileCanvas: MobileCanvasState = $state({
	currentLaneIndex: 0,
	currentLaneId: null,
	pxPerMs: MOBILE_PX_PER_DAY / MS_PER_DAY
});

// ---- S5-12 W3: the phone's fallback lane ---------------------------------
// A live document whose thread is not an active thread here (deleted here, or
// never known here) is never hidden: it is drawn in one fallback lane after
// the threads' lanes, shown only when such a document exists. Tested by
// `canvas.mobile.orphans.svelte.test.ts`; MobileCanvas draws its lanes from
// `mobileLanes()`.

/** The fallback lane's id (never a thread id). */
export const FALLBACK_LANE_ID = 'lane:fallback';
/** The fallback lane's name, as in the desktop shell. */
export const FALLBACK_LANE_NAME = 'Unfiled';

export interface MobileLane {
	/** The thread's id, or FALLBACK_LANE_ID. */
	id: string;
	name: string;
	fallback: boolean;
}

/** The phone's lanes: one per active thread, in order, then the fallback lane
 *  when a document's thread is not among them. */
/** C-MERGE (spec ch. 03, MG1): a thread merged into another has ended. */
export function isEnded(t: ThreadDto): boolean {
	return !!t.merged_into;
}

/** C-MERGE MG3: the threads a document can go in — no picker offers an ended
 *  thread. */
export function liveThreads(): ThreadDto[] {
	return canvas.threads.filter((t) => !isEnded(t));
}

/** C-MERGE MG2: an ended thread's mark, « merged into '{target}' on
 *  {YYYY-MM-DD} », the day in the device's local time; `null` for a live
 *  thread. */
export function endedMark(t: ThreadDto | undefined): string | null {
	if (!t || !isEnded(t)) return null;
	const day = t.ended_at ? new Date(t.ended_at) : null;
	const p = (n: number) => String(n).padStart(2, '0');
	const date = day && !isNaN(day.getTime()) ? `${day.getFullYear()}-${p(day.getMonth() + 1)}-${p(day.getDate())}` : '';
	return `merged into '${t.merged_into_name ?? t.merged_into}' on ${date}`;
}

export function mobileLanes(): MobileLane[] {
	const lanes: MobileLane[] = canvas.threads.map((t) => ({ id: t.id, name: t.name, fallback: false }));
	const known = new Set(canvas.threads.map((t) => t.id));
	if (canvas.documents.some((d) => !known.has(d.thread_id))) {
		lanes.push({ id: FALLBACK_LANE_ID, name: FALLBACK_LANE_NAME, fallback: true });
	}
	return lanes;
}

/** The id of the lane a document is drawn in. */
export function laneIdOf(doc: { thread_id: string }): string {
	return canvas.threads.some((t) => t.id === doc.thread_id) ? doc.thread_id : FALLBACK_LANE_ID;
}

export function setLaneIndex(i: number) {
	const lanes = mobileLanes();
	const max = Math.max(0, lanes.length - 1);
	mobileCanvas.currentLaneIndex = Math.min(max, Math.max(0, i));
	// C-HOST AT8: the lane picked is remembered by its id.
	mobileCanvas.currentLaneId = lanes[mobileCanvas.currentLaneIndex]?.id ?? null;
}

/** C-HOST AT8: the thread of the lane the person is on, by the lane's id.
 *  `undefined` when that lane is the fallback lane or its thread is gone.
 *  Before any lane is picked, the lane drawn at the current index. */
export function currentLaneThreadId(): string | undefined {
	const id = mobileCanvas.currentLaneId;
	if (id === null) return canvas.threads[mobileCanvas.currentLaneIndex]?.id;
	return canvas.threads.find((t) => t.id === id)?.id;
}

/** C-HOST AT8: after a reload, the centered lane follows the lane picked, by
 *  its id, wherever the reload put it. A lane that is gone leaves the index
 *  as it is (clamped to the lanes there are). */
export function followCurrentLane() {
	const lanes = mobileLanes();
	const id = mobileCanvas.currentLaneId;
	const at = id === null ? -1 : lanes.findIndex((l) => l.id === id);
	if (at >= 0) {
		mobileCanvas.currentLaneIndex = at;
	} else {
		mobileCanvas.currentLaneIndex = Math.min(Math.max(0, lanes.length - 1), Math.max(0, mobileCanvas.currentLaneIndex));
	}
}

export function nextLane() {
	setLaneIndex(mobileCanvas.currentLaneIndex + 1);
}

export function prevLane() {
	setLaneIndex(mobileCanvas.currentLaneIndex - 1);
}

export function setMobilePxPerMs(v: number) {
	mobileCanvas.pxPerMs = Math.min(
		MAX_MOBILE_PX_PER_MS,
		Math.max(MIN_MOBILE_PX_PER_MS, v)
	);
}
