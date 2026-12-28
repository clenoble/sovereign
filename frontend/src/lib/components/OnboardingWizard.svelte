<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { app } from '$lib/stores/app.svelte';
	import {
		checkAuthState,
		getOnboardingDesignation,
		validatePasswordPolicy,
		completeOnboarding,
		completeOnboardingPaired,
		consumePairQrPreview,
		toggleTheme
	} from '$lib/api/commands';
	import type {
		KeystrokeSampleDto,
		OnboardingData,
		PairPayloadPreview
	} from '$lib/api/commands';
	import BubblePreview from './BubblePreview.svelte';
	import QrScanner from './QrScanner.svelte';
	import { applyTheme, theme } from '$lib/stores/theme.svelte';
	import { device } from '$lib/stores/device.svelte';

	type FlowMode = 'first' | 'paired';
	type PairedInputMode = 'scan' | 'paste';

	// ---------------------------------------------------------------------------
	// Designation generator
	// ---------------------------------------------------------------------------
	const LATIN = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
	const NON_LATIN = [
		'\u03A9', '\u0394', '\u03A3', '\u039B', '\u03A0', '\u03B8', '\u03C6',
		'\u0416', '\u042F', '\u0429',
		'\u0924', '\u0915', '\u0926',
		'\u5C71', '\u9F8D',
		'\u05E9',
		'\u00DE', '\u00F0'
	];

	function generateDesignation(): string {
		const latin = Array.from({ length: 4 }, () =>
			LATIN[Math.floor(Math.random() * LATIN.length)]
		).join('');
		const suffix = NON_LATIN[Math.floor(Math.random() * NON_LATIN.length)];
		return `Ikshal-${latin}-${suffix}`;
	}

	// ---------------------------------------------------------------------------
	// Password strength (mirrors Rust implementation)
	// ---------------------------------------------------------------------------
	function strengthScore(pw: string): number {
		let score = 0;
		if (pw.length >= 12) score++;
		if (/[A-Z]/.test(pw)) score++;
		if (/[a-z]/.test(pw)) score++;
		if (/\d/.test(pw)) score++;
		if (/[^a-zA-Z0-9\s]/.test(pw)) score++;
		return score;
	}

	function strengthLabel(score: number): string {
		if (score === 0) return '';
		if (score <= 1) return 'Very weak';
		if (score <= 2) return 'Weak';
		if (score <= 3) return 'Fair';
		if (score <= 4) return 'Strong';
		return 'Very strong';
	}

	function strengthColor(score: number): string {
		if (score <= 1) return 'var(--error, #EF4444)';
		if (score <= 2) return 'var(--warning, #F59E0B)';
		if (score <= 3) return 'var(--accent-dim, #92610a)';
		if (score <= 4) return 'var(--success, #10B981)';
		return 'var(--success, #10B981)';
	}

	// ---------------------------------------------------------------------------
	// State
	// ---------------------------------------------------------------------------
	const BUBBLE_STYLES = ['icon', 'wave', 'spin', 'pulse', 'blink', 'rings', 'matrix', 'orbit', 'morph'] as const;

	let cryptoEnabled = $state(false);
	let step = $state(0);
	// Filled from the backend on mount (the persisted, reused designation).
	// generateDesignation() is only a fallback if that call fails.
	let designation = $state('');

	// Phase 5: paired-device flow.
	// `flowMode` is set by the welcome step.
	//   - 'first': default — full onboarding wizard.
	//   - 'paired': skip the personality steps; collect the offer QR +
	//     pairing code + new local password; submit
	//     `complete_onboarding_paired`, which runs the P3.1 handshake
	//     against the existing device.
	let flowMode = $state<FlowMode>('first');
	let qrPayload = $state('');
	let qrPin = $state('');
	let qrPreview = $state<PairPayloadPreview | null>(null);
	let qrPreviewError = $state('');
	let qrPreviewLoading = $state(false);
	// P3.1 handshake progress/error while complete_onboarding_paired runs
	// (it dials the existing device, proves the code, and can take a few
	// seconds — or fail with a wrong code).
	let pairingInProgress = $state(false);
	let pairingError = $state('');
	// rc2 (spec ch. 12, "While the account is being created"): one account
	// creation at a time, fresh or paired. While it runs, every button that
	// could start or leave it ("Get Started", "Skip this step", "Back") is
	// disabled and a status line says what is happening; a failure is shown
	// here (first-device flow; the paired flow keeps its own `pairingError`)
	// and gives the buttons back. The backend refuses a second request anyway
	// (ch. 07, Auth store) — this is one layer.
	let creating = $state(false);
	let createError = $state('');
	// Phase 4.4: camera-first input on the paired branch, with paste
	// fallback (the QrScanner component itself surfaces the fallback
	// option if the camera API isn't available).
	let pairedInputMode = $state<PairedInputMode>('scan');

	// The pairing code is 10 Crockford symbols, optionally dashed
	// ("XXXXX-XXXXX"); case and separators don't matter.
	let pairCodeOk = $derived(qrPin.replace(/[^a-zA-Z0-9]/g, '').length >= 10);

	function handleScannedPayload(payload: string) {
		qrPayload = payload;
		// After a successful scan, switch to paste mode so the user
		// sees what was decoded and can edit / re-scan if needed.
		pairedInputMode = 'paste';
		// The offer is plaintext (P3.1) — preview immediately, no code
		// needed yet.
		handlePreviewQr();
	}

	// Step 2 — Nickname
	let nickname = $state('');

	// Step 3 — Bubble style
	let bubbleStyle = $state<string>('icon');

	// Step 5 — Sample data
	let seedSampleData = $state(true);

	// Step 6 — Password
	let password = $state('');
	let passwordConfirm = $state('');
	let showPw = $state(false);
	let passwordStrength = $state(0);
	let passwordPolicyValid = $state(false);
	let passwordPolicyErrors = $state<string[]>([]);
	let policyDebounceTimer: ReturnType<typeof setTimeout> | null = null;

	// Step 7 — Duress password
	let duressPassword = $state('');
	let duressConfirm = $state('');
	let duressError = $state('');

	// Step 8 — Canary phrase
	let canaryPhrase = $state('');
	let canaryConfirm = $state('');

	// Step 9 — Keystroke enrollment
	let keystrokeSamples = $state<KeystrokeSampleDto[][]>([]);
	let currentKeystrokeInput = $state('');
	let currentKeyTimings = new Map<string, number>();
	let currentKeystrokes: KeystrokeSampleDto[] = [];

	// Step layouts:
	//   first + crypto:    [Welcome, Nickname, Bubble, Theme, Sample, Pw, Duress, Canary, Keystroke] = 9
	//   first + no-crypto: [Welcome, Nickname, Bubble, Theme, Sample]                                 = 5
	//   paired:            [Welcome, QR+PIN, Pw]                                                       = 3
	let totalSteps = $derived(
		flowMode === 'paired' ? 3 : cryptoEnabled ? 9 : 5
	);

	// The orchestrator bubble isn't used in the mobile UI, so the first-device
	// flow skips the Bubble step (index 2) on mobile. Internal `step` indices and
	// `totalSteps` stay the same (so the per-step switches below are untouched) —
	// step 2 is simply never landed on, and the displayed counter omits it.
	let mobileSkipBubble = $derived(flowMode !== 'paired' && device.isMobile);
	let displayTotal = $derived(mobileSkipBubble ? totalSteps - 1 : totalSteps);
	let displayStep = $derived(mobileSkipBubble && step > 2 ? step : step + 1);

	// Whether the Next button should be enabled for the current step.
	let canAdvance = $derived.by(() => {
		if (flowMode === 'paired') {
			switch (step) {
				case 0: return true; // Welcome
				case 1: return qrPreview !== null && pairCodeOk; // offer decoded + code typed
				case 2: return passwordPolicyValid
					&& password === passwordConfirm
					&& password.length > 0
					&& !pairingInProgress;
				default: return true;
			}
		}
		switch (step) {
			case 0: return true; // Welcome
			case 1: return true; // Nickname (optional)
			case 2: return true; // Bubble style (has default)
			case 3: return true; // Theme
			case 4: return true; // Sample data
			case 5: return passwordPolicyValid && password === passwordConfirm && password.length > 0;
			case 6: { // Duress (P5a): nothing set, or a matching pair that differs from the main one
				const duress = duressPassword.trim();
				const confirm = duressConfirm.trim();
				if (!duress && !confirm) return true;
				return duress.length > 0 && duress === confirm && duress !== password.trim();
			}
			case 7: { // Canary (P5b): nothing set, or a matching pair of at least 4 characters
				const phrase = canaryPhrase.trim();
				const confirm = canaryConfirm.trim();
				if (!phrase && !confirm) return true;
				return phrase.length >= 4 && phrase === confirm;
			}
			case 8: return true; // Keystroke — has skip
			default: return true;
		}
	});

	let isFinalStep = $derived(step === totalSteps - 1);

	// ---------------------------------------------------------------------------
	// Saying the step (spec ch. 12, C-TALK, TK3 and TK4)
	// ---------------------------------------------------------------------------
	// A screen reader is told that a new step appeared: its number and its title
	// through a live region that is always in the page (one inserted with its
	// text is not reliably read), and in the page's title, which TalkBack says
	// while it rests on the page itself. A focus moved onto a heading is not
	// followed by TalkBack, so it is not used.
	let stepContent: HTMLDivElement | undefined = $state();
	let stepSaid = $state('');
	let nextButton: HTMLButtonElement | undefined = $state();
	let pageTitle = '';

	$effect(() => {
		const said = `${step}|${flowMode}|${displayStep}|${displayTotal}`;
		void said;
		void tick().then(() => {
			const heading = stepContent?.querySelector('.wizard-title, .step-title');
			const title = (heading?.textContent ?? '').replace(/\s+/g, ' ').trim();
			const where = `Step ${displayStep} of ${displayTotal}`;
			stepSaid = title ? `${where}. ${title}` : where;
			if (typeof document !== 'undefined') {
				document.title = title ? `${title}, ${where.toLowerCase()} — ${pageTitle}` : pageTitle;
			}
		});
	});

	// On the last step, « Next » gives way to « Get Started », a button of its
	// own that takes the focus: TalkBack does not say the new words of a button
	// it already rests on, and it says a button the focus moves onto.
	$effect(() => {
		if (!isFinalStep) return;
		void tick().then(() => nextButton?.focus());
	});

	onMount(() => {
		pageTitle = document.title;
		return () => {
			document.title = pageTitle;
		};
	});

	// ---------------------------------------------------------------------------
	// Lifecycle
	// ---------------------------------------------------------------------------
	onMount(async () => {
		try {
			const result = await checkAuthState();
			cryptoEnabled = result.crypto_enabled;
		} catch {
			cryptoEnabled = false;
		}
		// Show the backend-owned designation that complete_onboarding will
		// persist — so the name here is exactly the one reused on every login.
		try {
			designation = await getOnboardingDesignation();
		} catch {
			designation = generateDesignation(); // fallback if the backend is unavailable
		}
	});

	// Debounced password policy validation
	$effect(() => {
		// Track password reactively
		const pw = password;
		passwordStrength = strengthScore(pw);

		if (policyDebounceTimer) clearTimeout(policyDebounceTimer);

		if (!pw) {
			passwordPolicyValid = false;
			passwordPolicyErrors = [];
			return;
		}

		policyDebounceTimer = setTimeout(async () => {
			try {
				const result = await validatePasswordPolicy(pw);
				passwordPolicyValid = result.valid;
				passwordPolicyErrors = result.errors;
			} catch {
				passwordPolicyValid = false;
				passwordPolicyErrors = ['Unable to validate password'];
			}
		}, 300);
	});

	// Duress password validation
	$effect(() => {
		// P5a: compared trimmed, as sent.
		const duress = duressPassword.trim();
		if (duress && duress === password.trim()) {
			duressError = 'Duress password must differ from your password.'; // P5i: the desktop's words
		} else {
			duressError = '';
		}
	});

	// ---------------------------------------------------------------------------
	// Handlers
	// ---------------------------------------------------------------------------
	function handleBack() {
		if (creating) return;
		if (step > 0) {
			step--;
			// Hop over the Bubble step (index 2) on mobile.
			if (mobileSkipBubble && step === 2) {
				step = 1;
			}
			// Returning to welcome resets the choice so the user can pick
			// the other flow.
			if (step === 0) {
				flowMode = 'first';
			}
		}
	}

	function handleNext() {
		if (creating) return;
		// P5a/P5b: Next follows canAdvance only; skipping is the Skip link's.
		if (!canAdvance) return;

		if (isFinalStep) {
			handleComplete();
			return;
		}

		// Welcome step: the choice cards normally drive the transition.
		// If the user clicks Next without picking, default to the first-
		// device flow (matches v0.0.4 behaviour).
		if (step === 0 && flowMode === 'first') {
			step = 1;
			return;
		}

		step++;
		// Hop over the Bubble step (index 2) on mobile.
		if (mobileSkipBubble && step === 2) {
			step = 3;
		}
	}

	function canSkipCurrentStep(): boolean {
		// Paired flow: nothing is skippable (welcome / QR / pw all required).
		if (flowMode === 'paired') return false;
		return step === 6 || step === 7 || step === 8;
	}

	async function handlePreviewQr() {
		qrPreviewError = '';
		qrPreviewLoading = true;
		qrPreview = null;
		try {
			// P3.1: the offer is plaintext, so the preview needs no code —
			// the code is only proven online during the final handshake.
			qrPreview = await consumePairQrPreview(qrPayload.trim(), '');
		} catch (e) {
			console.error('pairing preview failed:', e);
			qrPreviewError = "The pairing code couldn't be read. Scan it again.";
		}
		qrPreviewLoading = false;
	}

	function selectFirstDevice() {
		flowMode = 'first';
		step = 1;
	}

	function selectPairedDevice() {
		flowMode = 'paired';
		step = 1;
	}

	function handleSkip() {
		if (creating) return;
		if (!canSkipCurrentStep()) return;
		// P5c: a skipped step sends nothing.
		if (step === 6) {
			duressPassword = '';
			duressConfirm = '';
		} else if (step === 7) {
			canaryPhrase = '';
			canaryConfirm = '';
		}
		if (isFinalStep) {
			handleComplete();
			return;
		}
		step++;
	}

	// Field refs so Enter on the first field of a pair jumps to the second.
	let pwConfirmEl: HTMLInputElement | null = null;
	let duressConfirmEl: HTMLInputElement | null = null;
	let canaryConfirmEl: HTMLInputElement | null = null;
	let pairedPwConfirmEl: HTMLInputElement | null = null;

	// Soft-keyboard Enter handling. Without this, Enter does nothing and the
	// on-screen keyboard keeps covering the Next button. On the last field of
	// a step we dismiss the keyboard and advance (if allowed); otherwise we
	// hop to the next field.
	function onFieldEnter(e: KeyboardEvent, nextEl?: HTMLInputElement | null) {
		if (e.key !== 'Enter') return;
		e.preventDefault();
		if (nextEl) {
			nextEl.focus();
			return;
		}
		(e.currentTarget as HTMLElement).blur(); // dismiss the soft keyboard
		if (canAdvance) handleNext();
	}

	async function handleComplete() {
		// Single flight: every path here (Get Started, Skip on the last step,
		// Enter in the last field) passes this guard, set synchronously before
		// the first await so a second tap during key derivation is a no-op.
		if (creating) return;
		creating = true;
		createError = '';
		try {
			await runCompletion();
		} finally {
			creating = false;
		}
	}

	async function runCompletion() {
		// Paired flow: run the P3.1 handshake (dial the existing device,
		// prove the code, receive the keys) and persist the new install.
		if (flowMode === 'paired') {
			if (pairingInProgress) return;
			pairingInProgress = true;
			pairingError = '';
			try {
				await completeOnboardingPaired({
					qr_payload_b64: qrPayload.trim(),
					pin: qrPin.trim(),
					password: password.trim(),
					password_confirm: passwordConfirm.trim(), // P5f
					duress_password: null,
					nickname: null,
					bubble_style: null,
					canary_phrase: null,
					seed_sample_data: false
				});
				app.authState = 'login'; // user must now log in with the new local password
			} catch (e) {
				console.error('Paired onboarding failed:', e);
				const msg = String(e);
				if (msg.includes('Already onboarded')) {
					// P5h: the account exists; the way on is the login screen, as in P5e.
					app.authState = 'login';
				} else if (msg.includes('invalid proof')) {
					pairingError =
						'Wrong pairing code. Check the code shown on the existing device — after three wrong attempts you must generate a new QR there.';
				} else if (msg.includes('no active pairing offer') || msg.includes('expired')) {
					pairingError =
						'This pairing offer is no longer valid. Generate a fresh QR on the existing device and scan it again.';
				} else if (msg.includes('timed out')) {
					pairingError =
						'Could not reach the existing device. Make sure both devices are on the same network and its pairing screen is still open.';
				} else {
					pairingError = "The pairing didn't complete. Try again from the existing device.";
				}
			}
			pairingInProgress = false;
			return;
		}

		// P5d: the main password can change after step 6 (Back); check again at Create.
		if (cryptoEnabled && duressPassword.trim() && duressPassword.trim() === password.trim()) {
			step = 6;
			return;
		}

		const sendPassword = cryptoEnabled && password.trim() !== '';
		const sendDuress = cryptoEnabled && duressPassword.trim() !== '';
		const sendCanary = cryptoEnabled && canaryPhrase.trim() !== '';
		const data: OnboardingData = {
			nickname: nickname.trim() || null,
			bubble_style: bubbleStyle,
			seed_sample_data: seedSampleData,
			password: sendPassword ? password.trim() : null,
			duress_password: sendDuress ? duressPassword.trim() : null,
			canary_phrase: sendCanary ? canaryPhrase.trim() : null,
			// P5f: each confirmation is null exactly when its value is.
			password_confirm: sendPassword ? passwordConfirm.trim() : null,
			duress_confirm: sendDuress ? duressConfirm.trim() : null,
			canary_confirm: sendCanary ? canaryConfirm.trim() : null,
			keystrokes: cryptoEnabled ? keystrokeSamples : []
		};

		try {
			const result = await completeOnboarding(data);
			app.bubbleStyle = bubbleStyle;
			// P5e: account created, setup not finished — the backend's notice is shown at login.
			app.authState = result && result.incomplete ? 'login' : 'ready';
		} catch (e) {
			console.error('Onboarding failed:', e);
			const msg = String(e);
			if (msg.includes('Already onboarded')) {
				// P5e: the account exists; the way on is the login screen, not Create again.
				app.authState = 'login';
				return;
			}
			// On the screen, not only in a log (spec ch. 12).
			createError = "The account couldn't be created. Try again.";
		}
	}

	async function handleThemeToggle(name: 'dark' | 'light') {
		if (theme.current !== name) {
			try {
				await toggleTheme();
				applyTheme(name);
			} catch {
				applyTheme(name);
			}
		}
	}

	// ---------------------------------------------------------------------------
	// Keystroke enrollment handlers
	// ---------------------------------------------------------------------------
	function handleKeystrokeKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			e.preventDefault();
			submitKeystrokeSample();
			return;
		}
		// Typing timings are optional (spec ch. 07): an event without a key — what a
		// system autofill dispatches — is ignored, never recorded as a sample.
		if (!hasKey(e)) return;
		currentKeyTimings.set(e.key, Date.now());
	}

	function hasKey(e: KeyboardEvent): boolean {
		return typeof e.key === 'string' && e.key.length > 0;
	}

	function handleKeystrokeKeyup(e: KeyboardEvent) {
		if (!hasKey(e)) return;
		const pressTime = currentKeyTimings.get(e.key);
		if (pressTime) {
			currentKeystrokes.push({
				key: e.key,
				press_ms: pressTime,
				release_ms: Date.now()
			});
			currentKeyTimings.delete(e.key);
		}
	}

	function submitKeystrokeSample() {
		if (currentKeystrokeInput !== password) {
			currentKeystrokeInput = '';
			currentKeystrokes = [];
			currentKeyTimings.clear();
			return;
		}

		keystrokeSamples = [...keystrokeSamples, [...currentKeystrokes]];
		currentKeystrokeInput = '';
		currentKeystrokes = [];
		currentKeyTimings.clear();
	}
</script>

<div class="onboarding-overlay">
	<div class="wizard-card">
		<!-- Progress indicator -->
		<div class="progress-bar">
			<span class="progress-label">Step {displayStep} of {displayTotal}</span>
			<div class="progress-track">
				<div
					class="progress-fill"
					style="width: {(displayStep / displayTotal) * 100}%"
				></div>
			</div>
		</div>

		<!-- Step content -->
		<!-- The step, said when it appears (C-TALK TK3). Drawn already as the progress label and the heading. -->
		<p class="step-said" aria-live="assertive" aria-atomic="true">{stepSaid}</p>

		<div class="step-content" bind:this={stepContent}>
			<!-- Step 1: Welcome -->
			{#if step === 0}
				<div class="step-welcome">
					<h1 class="wizard-title">Welcome to Sovereign GE</h1>
					<div class="designation-display">
						<span class="designation-label">Your designation</span>
						<span class="designation-value">{designation}</span>
					</div>
					<p class="description">
						Sovereign GE is your personal, sovereign computing environment.
						Everything runs locally on your machine — your data, your AI, your rules.
					</p>
					<div class="flow-choice">
						<button class="flow-card" onclick={selectFirstDevice}>
							<span class="flow-card-title">First device</span>
							<span class="flow-card-desc">
								Set up a fresh workspace from scratch.
							</span>
						</button>
						{#if cryptoEnabled}
							<button class="flow-card" onclick={selectPairedDevice}>
								<span class="flow-card-title">Pair with existing device</span>
								<span class="flow-card-desc">
									Link this device to one you already use, so documents,
									threads, and the PII vault stay in sync.
								</span>
							</button>
						{/if}
					</div>
				</div>

			<!-- Paired flow: Step 2 = offer QR + pairing code -->
			{:else if flowMode === 'paired' && step === 1}
				<div class="step-paired-qr">
					<h2 class="step-title">Pair with your existing device</h2>
					<p class="description">
						On the existing device, open <strong>Settings &rarr; Devices &rarr;
						Pair a new device</strong>. Scan the QR it shows, then type the
						pairing code displayed next to it.
					</p>

					{#if pairedInputMode === 'scan'}
						<QrScanner
							onDecode={handleScannedPayload}
							onCancel={() => (pairedInputMode = 'paste')}
						/>
					{:else}
						<div class="field-group">
							<label class="field-label" for="pair-payload">Pairing offer</label>
							<textarea
								id="pair-payload"
								class="text-input"
								rows="4"
								placeholder="paste the offer text from the existing device"
								bind:value={qrPayload}
								onchange={handlePreviewQr}
							></textarea>
							<button
								class="link-btn"
								type="button"
								onclick={() => (pairedInputMode = 'scan')}
							>
								Scan with camera instead
							</button>
						</div>
					{/if}

					{#if qrPreviewLoading}
						<p class="description">Checking offer...</p>
					{/if}
					{#if qrPreviewError}
						<p class="error-text">{qrPreviewError}</p>
					{/if}
					{#if qrPreview}
						<div class="preview-box">
							<span class="preview-label">Offer found</span>
							<span class="preview-value">
								Pairing with <strong>{qrPreview.source_device_name}</strong>
							</span>
						</div>
					{/if}

					<div class="field-group">
						<label class="field-label" for="pair-pin">Pairing code</label>
						<input
							id="pair-pin"
							class="text-input"
							type="text"
							autocapitalize="characters"
							autocomplete="off"
							spellcheck="false"
							maxlength="11"
							placeholder="XXXXX-XXXXX"
							bind:value={qrPin}
							enterkeyhint="done"
							onkeydown={onFieldEnter}
						/>
						<p class="description">
							The code is shown on the existing device. Case doesn't matter;
							the dash is optional. It is checked when you finish the next
							step — three wrong attempts invalidate the QR.
						</p>
					</div>
				</div>

			<!-- Paired flow: Step 3 = local password -->
			{:else if flowMode === 'paired' && step === 2}
				<div class="step-password">
					<h2 class="step-title">Set this device's password</h2>
					<p class="description">
						This password locks the imported keys on this device only.
						It can differ from your existing device's password.
					</p>

					{#if pairingInProgress}
						<div class="preview-box">
							<span class="preview-label">Pairing</span>
							<span class="preview-value">
								Connecting to
								<strong>{qrPreview?.source_device_name ?? 'your existing device'}</strong>
								and proving the pairing code... keep its pairing screen open.
							</span>
						</div>
					{/if}
					{#if pairingError}
						<p class="error-text">{pairingError}</p>
					{/if}
					<div class="field-group">
						<label class="field-label" for="paired-pw-main">Password</label>
						<input
							id="paired-pw-main"
							type="password"
							class="text-input"
							placeholder="Enter password"
							bind:value={password}
							enterkeyhint="next"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="new-password"
							spellcheck="false"
							onkeydown={(e) => onFieldEnter(e, pairedPwConfirmEl)}
						/>
					</div>
					<div class="field-group">
						<label class="field-label" for="paired-pw-confirm">Confirm password</label>
						<input
							id="paired-pw-confirm"
							type="password"
							class="text-input"
							placeholder="Confirm password"
							bind:value={passwordConfirm}
							bind:this={pairedPwConfirmEl}
							enterkeyhint="done"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="new-password"
							spellcheck="false"
							onkeydown={onFieldEnter}
						/>
					</div>

					{#if password.length > 0}
						<div class="strength-section">
							<div class="strength-bar">
								{#each Array(5) as _, i}
									<div
										class="strength-segment"
										style="background: {i < passwordStrength
											? strengthColor(passwordStrength)
											: 'var(--bg-input, #1e1e26)'}"
									></div>
								{/each}
							</div>
							<span class="strength-label" style="color: {strengthColor(passwordStrength)}">
								{strengthLabel(passwordStrength)}
							</span>
						</div>
					{/if}

					{#if passwordPolicyErrors.length > 0}
						<ul class="validation-errors">
							{#each passwordPolicyErrors as err}
								<li>{err}</li>
							{/each}
						</ul>
					{/if}

					{#if passwordConfirm && password !== passwordConfirm}
						<p class="error-text">Passwords do not match</p>
					{/if}
				</div>

			<!-- Step 2: Nickname -->
			{:else if step === 1}
				<div class="step-nickname">
					<h2 class="step-title">Name your AI</h2>
					<p class="description">
						Give your AI assistant a nickname. This is how it will introduce itself.
					</p>
					<input
						type="text"
						class="text-input"
						aria-label="AI nickname"
						placeholder='e.g. "Ike", "T-Nine", "B4"...'
						bind:value={nickname}
						maxlength="32"
						enterkeyhint="next"
						onkeydown={onFieldEnter}
					/>
					<p class="hint">You can change this later in settings. Leave blank to skip.</p>
				</div>

			<!-- Step 3: Bubble Style -->
			{:else if step === 2}
				<div class="step-bubble">
					<h2 class="step-title">Choose a bubble style</h2>
					<p class="description">
						Pick how your AI assistant appears on screen.
					</p>
					<div class="bubble-grid">
						{#each BUBBLE_STYLES as s}
							<button
								class="bubble-option"
								class:selected={bubbleStyle === s}
								onclick={() => (bubbleStyle = s)}
							>
								<BubblePreview style={s} size={80} />
								<span class="bubble-label">{s}</span>
							</button>
						{/each}
					</div>
				</div>

			<!-- Step 4: Theme -->
			{:else if step === 3}
				<div class="step-theme">
					<h2 class="step-title">Choose your theme</h2>
					<p class="description">
						Select a visual theme for the interface.
					</p>
					<div class="theme-options">
						<button
							class="theme-btn"
							class:selected={theme.current === 'dark'}
							onclick={() => handleThemeToggle('dark')}
						>
							<div class="theme-preview dark-preview">
								<div class="preview-bar"></div>
								<div class="preview-body">
									<div class="preview-line"></div>
									<div class="preview-line short"></div>
								</div>
							</div>
							<span class="theme-label">Dark</span>
						</button>
						<button
							class="theme-btn"
							class:selected={theme.current === 'light'}
							onclick={() => handleThemeToggle('light')}
						>
							<div class="theme-preview light-preview">
								<div class="preview-bar"></div>
								<div class="preview-body">
									<div class="preview-line"></div>
									<div class="preview-line short"></div>
								</div>
							</div>
							<span class="theme-label">Light</span>
						</button>
					</div>
				</div>

			<!-- Step 5: Sample Data -->
			{:else if step === 4}
				<div class="step-sample-data">
					<h2 class="step-title">Sample data</h2>
					<p class="description">
						Load a set of example documents, threads, and contacts to explore
						Sovereign GE's features right away.
					</p>
					<button
						class="toggle-btn"
						class:active={seedSampleData}
						onclick={() => (seedSampleData = !seedSampleData)}
					>
						<div class="toggle-track">
							<div class="toggle-thumb"></div>
						</div>
						<span class="toggle-label">
							{seedSampleData ? 'Enabled' : 'Disabled'}
						</span>
					</button>
					<p class="hint">
						{seedSampleData
							? 'Sample documents and contacts will be created on first launch.'
							: 'You will start with a clean, empty workspace.'}
					</p>
				</div>

			<!-- Step 6: Password (crypto only) -->
			{:else if step === 5}
				<div class="step-password">
					<h2 class="step-title">Set your password</h2>
					<p class="description">
						This password encrypts your local data. Choose something strong.
					</p>
					<div class="recovery-note">
						<p>
							If you ever lose it, social recovery has your back: after setup,
							enrol five trusted guardians (Settings &rarr; Recovery). Each holds
							an encrypted key shard — never your data — and any 3 of the 5
							can help you restore your account. Your secrets stay yours as
							long as <strong>fewer than 3 of your 5 guardians collude</strong>.
						</p>
					</div>
					<div class="field-group">
						<label class="field-label" for="pw-main">Password</label>
						<input
							id="pw-main"
							type={showPw ? 'text' : 'password'}
							class="text-input"
							placeholder="Enter password"
							bind:value={password}
							enterkeyhint="next"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="new-password"
							spellcheck="false"
							onkeydown={(e) => onFieldEnter(e, pwConfirmEl)}
						/>
					</div>
					<div class="field-group">
						<label class="field-label" for="pw-confirm">Confirm password</label>
						<input
							id="pw-confirm"
							type={showPw ? 'text' : 'password'}
							class="text-input"
							placeholder="Confirm password"
							bind:value={passwordConfirm}
							bind:this={pwConfirmEl}
							enterkeyhint="done"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="new-password"
							spellcheck="false"
							onkeydown={onFieldEnter}
						/>
					</div>
					<label class="show-pw-toggle">
						<input type="checkbox" bind:checked={showPw} />
						Show password
					</label>

					<!-- Strength bar -->
					{#if password.length > 0}
						<div class="strength-section">
							<div class="strength-bar">
								{#each Array(5) as _, i}
									<div
										class="strength-segment"
										style="background: {i < passwordStrength
											? strengthColor(passwordStrength)
											: 'var(--bg-input, #1e1e26)'}"
									></div>
								{/each}
							</div>
							<span class="strength-label" style="color: {strengthColor(passwordStrength)}">
								{strengthLabel(passwordStrength)}
							</span>
						</div>
					{/if}

					<!-- Validation errors -->
					{#if passwordPolicyErrors.length > 0}
						<ul class="validation-errors">
							{#each passwordPolicyErrors as err}
								<li>{err}</li>
							{/each}
						</ul>
					{/if}

					{#if passwordConfirm && password !== passwordConfirm}
						<p class="error-text">Passwords do not match</p>
					{/if}
				</div>

			<!-- Step 7: Duress Password (crypto only) -->
			{:else if step === 6}
				<div class="step-duress">
					<h2 class="step-title">Duress password</h2>
					<p class="description">
						A secondary password that opens a decoy workspace. If you are ever
						forced to unlock your device, entering this password will show an
						innocuous environment instead of your real data.
					</p>
					<!-- K7 (spec ch. 12): what K6 means for a duress password; the field's description too. -->
					<p class="description" id="duress-manager-note">
						A password manager on this device may offer your main password when you unlock, and may
						offer to save this one. If you rely on a duress password, keep both out of any password
						manager.
					</p>
					<div class="field-group">
						<label class="field-label" for="duress-pw">Duress password</label>
						<input
							id="duress-pw"
							type={showPw ? 'text' : 'password'}
							class="text-input"
							aria-describedby="duress-manager-note"
							placeholder="Enter duress password"
							bind:value={duressPassword}
							enterkeyhint="next"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="off"
							spellcheck="false"
							onkeydown={(e) => onFieldEnter(e, duressConfirmEl)}
						/>
					</div>
					<div class="field-group">
						<label class="field-label" for="duress-confirm">Confirm</label>
						<input
							id="duress-confirm"
							type={showPw ? 'text' : 'password'}
							class="text-input"
							placeholder="Confirm duress password"
							bind:value={duressConfirm}
							bind:this={duressConfirmEl}
							enterkeyhint="done"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="off"
							spellcheck="false"
							onkeydown={onFieldEnter}
						/>
					</div>
					<label class="show-pw-toggle">
						<input type="checkbox" bind:checked={showPw} />
						Show password
					</label>

					{#if duressError}
						<p class="error-text">{duressError}</p>
					{/if}
					<!-- P5a: only once both fields are filled -->
					{#if duressPassword.trim() && duressConfirm.trim() && duressPassword.trim() !== duressConfirm.trim()}
						<p class="error-text">The two entries don't match.</p>
					{/if}

					<button class="skip-link" onclick={handleSkip} disabled={creating}>Skip this step</button>
				</div>

			<!-- Step 8: Canary Phrase (crypto only) -->
			{:else if step === 7}
				<div class="step-canary">
					<h2 class="step-title">Canary phrase</h2>
					<p class="description">
						A personal phrase displayed after login. If it ever changes or
						disappears, you will know your system has been tampered with.
					</p>
					<div class="field-group">
						<label class="field-label" for="canary-phrase">Canary phrase</label>
						<input
							id="canary-phrase"
							type={showPw ? 'text' : 'password'}
							class="text-input"
							placeholder="e.g. The cat sleeps on warm roofs"
							bind:value={canaryPhrase}
							enterkeyhint="next"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="off"
							spellcheck="false"
							onkeydown={(e) => onFieldEnter(e, canaryConfirmEl)}
						/>
					</div>
					<div class="field-group">
						<label class="field-label" for="canary-confirm">Confirm phrase</label>
						<input
							id="canary-confirm"
							type={showPw ? 'text' : 'password'}
							class="text-input"
							placeholder="Re-type your phrase"
							bind:value={canaryConfirm}
							bind:this={canaryConfirmEl}
							enterkeyhint="done"
							autocapitalize="off"
							autocorrect="off"
							autocomplete="off"
							spellcheck="false"
							onkeydown={onFieldEnter}
						/>
					</div>
					<label class="show-pw-toggle">
						<input type="checkbox" bind:checked={showPw} />
						Show phrase
					</label>

					{#if canaryPhrase.trim() && canaryPhrase.trim().length < 4}
						<p class="error-text">Phrase must be at least 4 characters</p>
					{/if}
					<!-- P5b: only once both fields are filled -->
					{#if canaryPhrase.trim() && canaryConfirm.trim() && canaryPhrase.trim() !== canaryConfirm.trim()}
						<p class="error-text">The two entries don't match.</p>
					{/if}

					<button class="skip-link" onclick={handleSkip} disabled={creating}>Skip this step</button>
				</div>

			<!-- Step 9: Keystroke Enrollment (crypto only) -->
			{:else if step === 8}
				<div class="step-keystroke">
					<h2 class="step-title">Keystroke enrollment</h2>
					<p class="description">
						Type your password 5 times so we can learn your typing rhythm.
						This adds a biometric layer to your login — even if someone knows
						your password, they cannot replicate your cadence.
					</p>

					<div class="keystroke-counter">
						Sample {Math.min(keystrokeSamples.length + 1, 5)} of 5
					</div>

					{#if keystrokeSamples.length < 5}
						<!-- Spec ch. 12, lot C: named by a label, as the wizard's other fields are. -->
						<label class="field-label" for="keystroke-sample">Password sample</label>
						<input
							id="keystroke-sample"
							type="password"
							class="text-input"
							placeholder="Type your password"
							bind:value={currentKeystrokeInput}
							autocomplete="off"
							onkeydown={handleKeystrokeKeydown}
							onkeyup={handleKeystrokeKeyup}
						/>
						{#if currentKeystrokeInput && currentKeystrokeInput !== password.slice(0, currentKeystrokeInput.length)}
							<p class="error-text">Does not match your password</p>
						{/if}
						<button
							class="submit-sample-btn"
							onclick={submitKeystrokeSample}
							disabled={currentKeystrokeInput !== password}
						>
							Submit sample
						</button>
					{:else}
						<div class="keystroke-complete">
							All 5 samples collected. You are ready to proceed.
						</div>
					{/if}

					<div class="sample-dots">
						{#each Array(5) as _, i}
							<div
								class="sample-dot"
								class:filled={i < keystrokeSamples.length}
							></div>
						{/each}
					</div>

					<button class="skip-link" onclick={handleSkip} disabled={creating}>Skip this step</button>
				</div>
			{/if}
		</div>

		<!-- While the account is being created (spec ch. 12): say so. -->
		{#if creating}
			<div class="creating-status" role="status" aria-live="polite">
				<span class="spinner" aria-hidden="true"></span>
				{#if flowMode === 'paired'}
					Creating your account from your existing device…
				{:else}
					Creating your account…
				{/if}
			</div>
		{/if}
		{#if createError && flowMode === 'first'}
			<p class="error-text create-error" role="alert">{createError}</p>
		{/if}

		<!-- Navigation -->
		<div class="nav-row">
			{#if step > 0}
				<button class="nav-btn back-btn" onclick={handleBack} disabled={creating}>
					Back
				</button>
			{:else}
				<div></div>
			{/if}

			{#if isFinalStep}
				<button
					class="nav-btn next-btn"
					bind:this={nextButton}
					onclick={handleNext}
					disabled={creating || !canAdvance}
				>
					Get Started
				</button>
			{:else}
				<button
					class="nav-btn next-btn"
					onclick={handleNext}
					disabled={creating || !canAdvance}
				>
					Next
				</button>
			{/if}
		</div>
	</div>
</div>

<style>
	/* ===================================================================
	   Overlay
	   =================================================================== */
	.onboarding-overlay {
		position: fixed;
		inset: 0;
		z-index: 1000;
		background: var(--bg-primary, #1a1a20);
		display: flex;
		align-items: center;
		justify-content: center;
	}

	/* ===================================================================
	   Card
	   =================================================================== */
	.wizard-card {
		width: 560px;
		max-height: 90vh;
		display: flex;
		flex-direction: column;
		background: var(--bg-panel, #252530);
		border: 1px solid var(--border, #333340);
		border-radius: 16px;
		padding: 32px 40px;
		overflow-y: auto;
	}

	/* ===================================================================
	   Progress
	   =================================================================== */
	.progress-bar {
		margin-bottom: 28px;
	}

	/* Said by a screen reader, not drawn: the step is drawn by its label and its heading. */
	.step-said {
		position: absolute;
		width: 1px;
		height: 1px;
		margin: 0;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}

	.progress-label {
		display: block;
		font-size: 0.75rem;
		color: var(--text-muted, #666);
		margin-bottom: 8px;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.progress-track {
		width: 100%;
		height: 4px;
		background: var(--bg-input, #1e1e26);
		border-radius: 2px;
		overflow: hidden;
	}

	.progress-fill {
		height: 100%;
		background: var(--accent, #F59E0B);
		border-radius: 2px;
		transition: width 0.3s ease;
	}

	/* ===================================================================
	   Step content area
	   =================================================================== */
	.step-content {
		flex: 1;
		min-height: 320px;
		display: flex;
		flex-direction: column;
	}

	.step-content > div {
		display: flex;
		flex-direction: column;
	}

	/* ===================================================================
	   Typography
	   =================================================================== */
	.wizard-title {
		font-size: 1.8rem;
		font-weight: 700;
		color: var(--accent, #F59E0B);
		margin: 0 0 24px 0;
		text-align: center;
	}

	.step-title {
		font-size: 1.3rem;
		font-weight: 600;
		color: var(--text-primary, #e0e0e0);
		margin: 0 0 8px 0;
	}

	.description {
		color: var(--text-secondary, #999);
		font-size: 0.9rem;
		line-height: 1.5;
		margin: 0 0 20px 0;
	}

	.description.muted {
		color: var(--text-muted, #666);
		font-size: 0.85rem;
	}

	.hint {
		color: var(--text-muted, #666);
		font-size: 0.8rem;
		margin: 8px 0 0 0;
	}

	.recovery-note {
		background: var(--bg-input, #1e1e26);
		border: 1px solid var(--border, #2a2a35);
		border-radius: 8px;
		padding: 12px 14px;
		margin: 0 0 20px 0;
	}

	.recovery-note p {
		color: var(--text-secondary, #999);
		font-size: 0.82rem;
		line-height: 1.5;
		margin: 0;
	}

	.recovery-note strong {
		color: var(--text-primary, #eee);
		font-weight: 600;
	}

	/* ===================================================================
	   Designation (Step 1)
	   =================================================================== */
	.designation-display {
		text-align: center;
		margin-bottom: 24px;
		padding: 16px;
		background: var(--bg-input, #1e1e26);
		border: 1px solid var(--border, #333340);
		border-radius: 10px;
	}

	.designation-label {
		display: block;
		font-size: 0.75rem;
		color: var(--text-muted, #666);
		text-transform: uppercase;
		letter-spacing: 0.06em;
		margin-bottom: 6px;
	}

	.designation-value {
		font-size: 1.4rem;
		font-weight: 600;
		color: var(--text-primary, #e0e0e0);
		font-family: 'Consolas', 'Fira Code', monospace;
		letter-spacing: 0.04em;
	}

	/* ===================================================================
	   Welcome flow choice (Phase 5: paired-device branch)
	   =================================================================== */
	.flow-choice {
		display: flex;
		flex-direction: column;
		gap: 12px;
		margin-top: 8px;
	}

	.flow-card {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 16px 20px;
		background: var(--bg-input, #1e1e26);
		border: 1px solid var(--border, #333340);
		border-radius: 10px;
		text-align: left;
		cursor: pointer;
		color: inherit;
		transition: border-color 0.15s, background 0.15s;
	}

	.flow-card:hover {
		border-color: var(--accent, #F59E0B);
		background: var(--bg-hover);
	}

	.flow-card-title {
		font-size: 1rem;
		font-weight: 600;
		color: var(--text-primary, #e0e0e0);
	}

	.flow-card-desc {
		font-size: 0.85rem;
		color: var(--text-muted, #666);
		line-height: 1.4;
	}

	.preview-box {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 14px;
		background: var(--bg-input, #1e1e26);
		border-left: 3px solid var(--success, #10b981);
		border-radius: 4px;
		margin-top: 12px;
	}

	.preview-label {
		font-size: 0.7rem;
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--success, #10b981);
	}

	.preview-value {
		font-size: 0.9rem;
		color: var(--text-primary);
	}

	.link-btn {
		background: none;
		border: none;
		color: var(--accent, #f59e0b);
		font-size: 0.8rem;
		padding: 4px 0;
		margin-top: 4px;
		cursor: pointer;
		text-decoration: underline;
		align-self: flex-start;
	}
	.link-btn:hover {
		opacity: 0.8;
	}

	/* ===================================================================
	   Inputs
	   =================================================================== */
	.text-input {
		width: 100%;
		padding: 12px 16px;
		background: var(--bg-input, #1e1e26);
		border: 1px solid var(--border, #333340);
		border-radius: 8px;
		color: var(--text-primary, #e0e0e0);
		font-size: 0.95rem;
		outline: none;
		box-sizing: border-box;
		transition: border-color 0.15s;
	}

	.text-input:focus {
		border-color: var(--accent, #F59E0B);
	}

	.text-input::placeholder {
		color: var(--text-muted, #666);
	}

	.field-group {
		margin-bottom: 14px;
	}

	.show-pw-toggle {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 0.85rem;
		color: var(--text-secondary, #999);
		cursor: pointer;
		user-select: none;
	}

	.field-label {
		display: block;
		font-size: 0.8rem;
		color: var(--text-secondary, #999);
		margin-bottom: 6px;
		font-weight: 500;
	}

	/* ===================================================================
	   Bubble grid (Step 3)
	   =================================================================== */
	.bubble-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 12px;
		margin-top: 4px;
	}

	.bubble-option {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		padding: 12px;
		background: var(--bg-input, #1e1e26);
		border: 2px solid var(--border, #333340);
		border-radius: 12px;
		cursor: pointer;
		transition: border-color 0.15s, background 0.15s;
	}

	.bubble-option:hover {
		background: var(--bg-hover, #30303d);
	}

	.bubble-option.selected {
		border-color: var(--accent, #F59E0B);
		background: var(--bg-hover, #30303d);
	}

	.bubble-label {
		font-size: 0.75rem;
		color: var(--text-secondary, #999);
		text-transform: capitalize;
	}

	.bubble-option.selected .bubble-label {
		color: var(--accent, #F59E0B);
		font-weight: 600;
	}

	/* ===================================================================
	   Theme toggle (Step 4)
	   =================================================================== */
	.theme-options {
		display: flex;
		gap: 20px;
		justify-content: center;
		margin-top: 8px;
	}

	.theme-btn {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		padding: 16px;
		background: var(--bg-input, #1e1e26);
		border: 2px solid var(--border, #333340);
		border-radius: 12px;
		cursor: pointer;
		transition: border-color 0.15s;
		min-width: 140px;
	}

	.theme-btn:hover {
		background: var(--bg-hover, #30303d);
	}

	.theme-btn.selected {
		border-color: var(--accent, #F59E0B);
	}

	.theme-preview {
		width: 120px;
		height: 80px;
		border-radius: 8px;
		overflow: hidden;
		border: 1px solid var(--border, #333340);
	}

	.dark-preview {
		background: #1a1a20;
	}

	.dark-preview .preview-bar {
		height: 16px;
		background: #252530;
		border-bottom: 1px solid #333340;
	}

	.dark-preview .preview-body {
		padding: 8px;
	}

	.dark-preview .preview-line {
		height: 6px;
		background: #333340;
		border-radius: 3px;
		margin-bottom: 6px;
	}

	.dark-preview .preview-line.short {
		width: 60%;
	}

	.light-preview {
		background: #f5f5f0;
	}

	.light-preview .preview-bar {
		height: 16px;
		background: #ffffff;
		border-bottom: 1px solid #d0d0c0;
	}

	.light-preview .preview-body {
		padding: 8px;
	}

	.light-preview .preview-line {
		height: 6px;
		background: #d0d0c0;
		border-radius: 3px;
		margin-bottom: 6px;
	}

	.light-preview .preview-line.short {
		width: 60%;
	}

	.theme-label {
		font-size: 0.85rem;
		color: var(--text-secondary, #999);
		font-weight: 500;
	}

	.theme-btn.selected .theme-label {
		color: var(--accent, #F59E0B);
		font-weight: 600;
	}

	/* ===================================================================
	   Toggle (Step 5)
	   =================================================================== */
	.toggle-btn {
		display: flex;
		align-items: center;
		gap: 12px;
		background: none;
		border: none;
		cursor: pointer;
		padding: 8px 0;
	}

	.toggle-track {
		width: 48px;
		height: 26px;
		border-radius: 13px;
		background: var(--bg-input, #1e1e26);
		border: 1px solid var(--border, #333340);
		position: relative;
		transition: background 0.2s, border-color 0.2s;
	}

	.toggle-btn.active .toggle-track {
		background: var(--accent, #F59E0B);
		border-color: var(--accent, #F59E0B);
	}

	.toggle-thumb {
		position: absolute;
		top: 3px;
		left: 3px;
		width: 18px;
		height: 18px;
		border-radius: 50%;
		background: var(--text-muted, #666);
		transition: transform 0.2s, background 0.2s;
	}

	.toggle-btn.active .toggle-thumb {
		transform: translateX(22px);
		background: #fff;
	}

	.toggle-label {
		font-size: 0.9rem;
		color: var(--text-primary, #e0e0e0);
		font-weight: 500;
	}

	/* ===================================================================
	   Strength bar (Step 6)
	   =================================================================== */
	.strength-section {
		display: flex;
		align-items: center;
		gap: 12px;
		margin-bottom: 12px;
	}

	.strength-bar {
		display: flex;
		gap: 4px;
		flex: 1;
	}

	.strength-segment {
		flex: 1;
		height: 6px;
		border-radius: 3px;
		transition: background 0.2s;
	}

	.strength-label {
		font-size: 0.75rem;
		font-weight: 600;
		white-space: nowrap;
	}

	.validation-errors {
		list-style: none;
		padding: 0;
		margin: 0 0 12px 0;
	}

	.validation-errors li {
		color: var(--error, #EF4444);
		font-size: 0.8rem;
		padding: 2px 0;
	}

	.validation-errors li::before {
		content: '\2022';
		margin-right: 6px;
	}

	.error-text {
		color: var(--error, #EF4444);
		font-size: 0.8rem;
		margin: 4px 0 8px 0;
	}

	/* ===================================================================
	   Skip link (Steps 7-9)
	   =================================================================== */
	.skip-link {
		background: none;
		border: none;
		color: var(--text-muted, #666);
		font-size: 0.8rem;
		cursor: pointer;
		text-decoration: underline;
		text-underline-offset: 3px;
		padding: 8px 0;
		margin-top: 12px;
		align-self: center;
		transition: color 0.15s;
	}

	.skip-link:hover:not(:disabled) {
		color: var(--text-secondary, #999);
	}

	.skip-link:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	/* ===================================================================
	   Account creation in progress (spec ch. 12)
	   =================================================================== */
	.creating-status {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		margin: 12px 0 0 0;
		font-size: 0.85rem;
		color: var(--text-primary, #e0e0e0);
	}

	.spinner {
		width: 16px;
		height: 16px;
		flex: none;
		border-radius: 50%;
		border: 2px solid var(--border, #333340);
		border-top-color: var(--accent, #F59E0B);
		animation: creating-spin 0.9s linear infinite;
	}

	@keyframes creating-spin {
		to {
			transform: rotate(360deg);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.spinner {
			animation-duration: 2.4s;
		}
	}

	.create-error {
		text-align: center;
		margin: 12px 0 0 0;
	}

	/* ===================================================================
	   Keystroke enrollment (Step 9)
	   =================================================================== */
	.keystroke-counter {
		font-size: 1.1rem;
		font-weight: 600;
		color: var(--accent, #F59E0B);
		text-align: center;
		margin-bottom: 16px;
	}

	.submit-sample-btn {
		margin-top: 10px;
		padding: 10px 20px;
		background: var(--accent, #F59E0B);
		color: #000;
		border: none;
		border-radius: 8px;
		font-size: 0.85rem;
		font-weight: 600;
		cursor: pointer;
		align-self: center;
		transition: background 0.15s;
	}

	.submit-sample-btn:hover:not(:disabled) {
		background: var(--accent-hover, #D97706);
	}

	.submit-sample-btn:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.sample-dots {
		display: flex;
		gap: 10px;
		justify-content: center;
		margin-top: 16px;
	}

	.sample-dot {
		width: 12px;
		height: 12px;
		border-radius: 50%;
		background: var(--bg-input, #1e1e26);
		border: 2px solid var(--border, #333340);
		transition: background 0.2s, border-color 0.2s;
	}

	.sample-dot.filled {
		background: var(--accent, #F59E0B);
		border-color: var(--accent, #F59E0B);
	}

	.keystroke-complete {
		text-align: center;
		color: var(--success, #10B981);
		font-size: 0.9rem;
		font-weight: 500;
		padding: 20px 0;
	}

	/* ===================================================================
	   Navigation
	   =================================================================== */
	.nav-row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-top: 28px;
		padding-top: 20px;
		border-top: 1px solid var(--border, #333340);
	}

	.nav-btn {
		padding: 10px 24px;
		border-radius: 8px;
		font-size: 0.9rem;
		font-weight: 600;
		cursor: pointer;
		transition: background 0.15s, opacity 0.15s;
	}

	.back-btn {
		background: var(--bg-input, #1e1e26);
		color: var(--text-secondary, #999);
		border: 1px solid var(--border, #333340);
	}

	.back-btn:hover:not(:disabled) {
		background: var(--bg-hover, #30303d);
		color: var(--text-primary, #e0e0e0);
	}

	.back-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.next-btn {
		background: var(--accent, #F59E0B);
		color: #000;
		border: none;
	}

	.next-btn:hover:not(:disabled) {
		background: var(--accent-hover, #D97706);
	}

	.next-btn:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}
</style>
