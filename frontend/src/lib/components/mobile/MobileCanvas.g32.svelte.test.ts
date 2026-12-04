/** A lane in time order (spec ch. 03, C-DOC, G32; v0.0.14), the phone's half: a lane's cards come in the order the
 *  service gives, whatever their `modified_at` says, and each card's place is its shown time, so that an ended lane's
 *  card edited after the merge is drawn at the end date (MG2 on the phone). Decided by the project owner
 *  (2026-11-25). Written before the code, by another author than the contract's and the code's; whoever implements
 *  it does not edit this file, and a test that looks wrong is reported. The service's half is held in
 *  `sovereign-functions-test` (`tests/lane_in_time.rs`), the desktop's in the shell (`g32_tests.rs`).
 *
 *  **Seam, named by the test author:** each document the phone's canvas receives carries `shown_at` (an ISO time,
 *  as `modified_at`), and the documents come in the service's order, earliest first. **What the phone receives is
 *  `canvas_load`'s documents** (`canvas.documents`, through `timelineLayout`): the contract names the app's
 *  `list_documents`, which the phone does not call. Reported with these tests.
 *
 *  **Readings chosen:** the phone draws the newest on top, so the service's last is the lane's first card; a card's
 *  place is read from its `top`, at a fixed clock, as the canvas computes it from the time (the anti-collision push
 *  only moves a card down, and a lone card is not pushed). The narrow scan reads `MobileCanvas.svelte`: no
 *  `.sort(..)` whose comparator names `modified_at` or `created_at`. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from '@testing-library/svelte';
import { tick } from 'svelte';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import type { CanvasDocDto, ThreadDto } from '$lib/api/commands';
import { mockTauriCommand } from '$lib/test/tauri';
import MobileCanvas from './MobileCanvas.svelte';
import { canvas, mobileCanvas, setLaneIndex, MOBILE_PX_PER_DAY } from '$lib/stores/canvas.svelte';

const NOW = new Date('2026-11-26T12:00:00.000Z');
const ENDED_AT = '2026-11-20T08:00:00.000Z';
const TRACK_TOP_PADDING = 36; // MobileCanvas's own constant: the space below the « Now » marker

const LIVE: ThreadDto = { id: 'thread:live', name: 'Live', description: '', created_at: '2026-01-01T00:00:00Z' };
const ENDED: ThreadDto = {
	id: 'thread:ended',
	name: 'Ended',
	description: '',
	created_at: '2026-01-02T00:00:00Z',
	merged_into: 'thread:live',
	merged_into_name: 'Live',
	ended_at: ENDED_AT
};

type Doc = CanvasDocDto & { shown_at: string };

function doc(id: string, title: string, thread: string, modified: string, shown: string = modified): Doc {
	return {
		id,
		title,
		thread_id: thread,
		is_owned: true,
		spatial_x: 0,
		spatial_y: 0,
		created_at: '2026-11-01T00:00:00.000Z',
		modified_at: modified,
		shown_at: shown,
		reliability_classification: null,
		reliability_score: null,
		source_url: null
	};
}

/** The active lane's cards, top to bottom: (title, top in px). */
function cardsOf(container: HTMLElement): Array<[string, number]> {
	const lane = container.querySelector('section.lane.active');
	expect(lane, 'the active lane is drawn').not.toBeNull();
	return Array.from(lane!.querySelectorAll<HTMLElement>('button.card')).map((c) => [
		c.querySelector('.card-title')?.textContent?.trim() ?? '',
		parseFloat(c.style.top)
	]);
}

beforeEach(() => {
	vi.useFakeTimers({ toFake: ['Date'] });
	vi.setSystemTime(NOW);
	canvas.threads = [LIVE, ENDED];
	canvas.documents = [];
	canvas.loaded = true;
	mobileCanvas.pxPerMs = MOBILE_PX_PER_DAY / 86_400_000; // the default zoom, above the low-detail threshold
	mobileCanvas.currentLaneIndex = 0;
	mobileCanvas.currentLaneId = null;
	mockTauriCommand('canvas_load', () => ({ documents: [], threads: [LIVE, ENDED], relationships: [], milestones: [] }));
});

afterEach(() => {
	vi.useRealTimers();
});

describe('G32 on the phone', () => {
	it("a lane's cards come in the service's order, whatever their modified_at says", async () => {
		// The service's order, earliest first: « First » then « Second », although « First » says a later edit.
		canvas.documents = [
			doc('document:1', 'First', LIVE.id, '2026-11-26T10:00:00.900Z'),
			doc('document:2', 'Second', LIVE.id, '2026-11-26T10:00:00.100Z')
		];
		setLaneIndex(0);
		const r = render(MobileCanvas);
		await tick();
		expect(cardsOf(r.container).map(([t]) => t), 'G32: the newest in the service order on top').toEqual([
			'Second',
			'First'
		]);
	});

	it("an ended lane's card edited after the merge is drawn at the end date", async () => {
		canvas.documents = [doc('document:3', 'Edited after', ENDED.id, '2026-11-25T09:00:00.000Z', ENDED_AT)];
		setLaneIndex(1);
		const r = render(MobileCanvas);
		await tick();
		const cards = cardsOf(r.container);
		expect(cards.map(([t]) => t)).toEqual(['Edited after']);
		const want = (NOW.getTime() - new Date(ENDED_AT).getTime()) * mobileCanvas.pxPerMs + TRACK_TOP_PADDING;
		expect(Math.abs(cards[0][1] - want), `G32 (MG2): drawn at the end date: top ${cards[0][1]}, want ${want}`).toBeLessThan(1);
	});
});

/** The `.sort(` calls of `text` whose comparator names an edit or a creation time. */
function timeSorts(text: string): string[] {
	const found: string[] = [];
	let from = 0;
	for (;;) {
		const i = text.indexOf('.sort(', from);
		if (i < 0) break;
		let depth = 0;
		let end = i + 5;
		for (let k = i + 5; k < text.length; k++) {
			if (text[k] === '(') depth++;
			if (text[k] === ')' && --depth === 0) {
				end = k;
				break;
			}
		}
		const call = text.slice(i, end + 1);
		if (/modified_at|created_at/.test(call)) found.push(call.replace(/\s+/g, ' '));
		from = end + 1;
	}
	return found;
}

describe('G32, the narrow scan', () => {
	it("no sort of the phone's canvas compares an edit or creation time", () => {
		const text = readFileSync(resolve(process.cwd(), 'src/lib/components/mobile/MobileCanvas.svelte'), 'utf8');
		const found = timeSorts(text);
		expect(found, found.join('\n')).toEqual([]);
	});

	it('the scan finds what it looks for', () => {
		const sample =
			'list.sort((a, b) => new Date(b.modified_at).getTime() - new Date(a.modified_at).getTime());\nx.sort((a, b) => a.y - b.y);';
		expect(timeSorts(sample)).toHaveLength(1);
	});
});
