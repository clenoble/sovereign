import { beforeEach, describe, expect, it } from 'vitest';
import {
	app,
	confirmPendingAction,
	rejectPendingAction
} from './app.svelte';
import { chat } from './chat.svelte';
import { mockTauriCommand } from '$lib/test/tauri';

// C-TALK TK6 (spec ch. 12): a failure is told in a sentence that says what did not happen.
const SAYS_WHAT_FAILED = /n't\b|\bnot\b|\bfailed\b|\bunable\b|\bcannot\b/i;

beforeEach(() => {
	app.bubbleState = 'Idle';
	app.pendingAction = null;
	app.activeSuggestion = null;
	app.searchVisible = false;
	app.orchestratorAvailable = false;
	app.modelPanelVisible = false;
	app.inboxVisible = false;
	app.contactPanelState = null;
	app.authState = 'checking';
	app.settingsVisible = false;
	app.contextMenu = null;
	app.skillsPanelVisible = false;
	app.bubbleStyle = 'icon';

	chat.messages = [];
	chat.generating = false;
	chat.input = '';
	chat.visible = false;
});

describe('app store — initial defaults', () => {
	it('starts in checking auth state', () => {
		expect(app.authState).toBe('checking');
	});

	it('has no pending action by default', () => {
		expect(app.pendingAction).toBeNull();
	});

	it('all panels start hidden', () => {
		expect(app.searchVisible).toBe(false);
		expect(app.modelPanelVisible).toBe(false);
		expect(app.inboxVisible).toBe(false);
		expect(app.settingsVisible).toBe(false);
		expect(app.skillsPanelVisible).toBe(false);
	});

	it('bubble starts Idle with default style "icon"', () => {
		expect(app.bubbleState).toBe('Idle');
		expect(app.bubbleStyle).toBe('icon');
	});
});

describe('confirmPendingAction', () => {
	it('clears pendingAction, pushes "Approved." system message, and invokes approve_action', async () => {
		const invocations: string[] = [];
		mockTauriCommand('approve_action', () => {
			invocations.push('approve_action');
			return undefined;
		});

		app.pendingAction = {
			action: 'create_doc',
			level: 'Modify',
			description: 'Create new document'
		};

		await confirmPendingAction();

		expect(app.pendingAction).toBeNull();
		expect(invocations).toEqual(['approve_action']);
		expect(chat.messages).toHaveLength(1);
		expect(chat.messages[0].role).toBe('system');
		expect(chat.messages[0].text).toBe('Approved.');
	});

	it('clears pendingAction BEFORE invoking — even if the backend call throws, state stays cleared', async () => {
		mockTauriCommand('approve_action', () => {
			throw new Error('backend unavailable');
		});

		app.pendingAction = {
			action: 'x',
			level: 'y',
			description: 'z'
		};

		await confirmPendingAction();

		expect(app.pendingAction).toBeNull();
		// Both messages: "Approved." (optimistic), then a sentence saying the approval
		// failed; the error's own text goes to the console's log, not to the chat (C-TALK TK6).
		const texts = chat.messages.map((m) => m.text);
		expect(texts).toContain('Approved.');
		expect(
			texts.filter((t) => /approv/i.test(t) && SAYS_WHAT_FAILED.test(t)),
			'a message that says the approval did not happen'
		).not.toEqual([]);
		expect(
			texts.filter((t) => t.toLowerCase().includes('backend unavailable')),
			"the error's own text is in no message"
		).toEqual([]);
	});

	it('does not throw even when approveAction rejects', async () => {
		mockTauriCommand('approve_action', () => {
			throw new Error('boom');
		});
		app.pendingAction = { action: 'a', level: 'b', description: 'c' };

		// Should resolve (the function catches internally)
		await expect(confirmPendingAction()).resolves.toBeUndefined();
	});
});

describe('rejectPendingAction', () => {
	it('clears pendingAction, pushes "Rejected." system message, and forwards the reason', async () => {
		let receivedArgs: unknown = null;
		mockTauriCommand('reject_action', (args) => {
			receivedArgs = args;
			return undefined;
		});

		app.pendingAction = { action: 'x', level: 'y', description: 'z' };

		await rejectPendingAction('user said no');

		expect(app.pendingAction).toBeNull();
		expect(receivedArgs).toEqual({ reason: 'user said no' });
		expect(chat.messages.some((m) => m.text === 'Rejected.')).toBe(true);
	});

	it('handles backend errors with a system message saying the rejection failed, not the error, and keeps pendingAction cleared', async () => {
		mockTauriCommand('reject_action', () => {
			throw new Error('rejection failed');
		});
		app.pendingAction = { action: 'x', level: 'y', description: 'z' };

		await rejectPendingAction('whatever');

		expect(app.pendingAction).toBeNull();
		const texts = chat.messages.map((m) => m.text);
		expect(texts).toContain('Rejected.');
		// A sentence saying the rejection failed; the error's own text goes to the
		// console's log, not to the chat (C-TALK TK6).
		expect(
			texts.filter((t) => /reject/i.test(t) && SAYS_WHAT_FAILED.test(t)),
			'a message that says the rejection did not happen'
		).not.toEqual([]);
		expect(
			texts.filter((t) => t.toLowerCase().includes('rejection failed')),
			"the error's own text is in no message"
		).toEqual([]);
	});

	it('forwards an empty reason as-is', async () => {
		let receivedArgs: unknown = null;
		mockTauriCommand('reject_action', (args) => {
			receivedArgs = args;
			return undefined;
		});
		app.pendingAction = { action: 'a', level: 'b', description: 'c' };

		await rejectPendingAction('');

		expect(receivedArgs).toEqual({ reason: '' });
	});
});
