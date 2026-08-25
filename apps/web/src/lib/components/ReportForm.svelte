<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import { apiFetch } from '$lib/api/client';

	export let locationId: string;

	const dispatch = createEventDispatcher();

	let values: Record<string, string> = { sound: '', lighting: '', crowd: '', fragrance: 'none' };
	let notes = '';
	let submitting = false;
	let done = false;

	const opts = {
		sound:     ['silent','quiet','low_hum','moderate','loud'],
		lighting:  ['natural','dim','bright','fluorescent','flickering'],
		crowd:     ['empty','spaced','moderate','crowded','packed'],
		fragrance: ['none','mild','moderate','strong'],
	};

	const fields: [string, string, string[]][] = [
		['Sound',     'sound',     opts.sound],
		['Lighting',  'lighting',  opts.lighting],
		['Crowd',     'crowd',     opts.crowd],
		['Fragrance', 'fragrance', opts.fragrance],
	];

	function fmt(v: string) { return v.replace(/_/g, ' '); }

	async function submit() {
		if (!values.sound || !values.lighting || !values.crowd) return;
		submitting = true;

		try {
			await apiFetch('/reports', {
				method: 'POST',
				body: JSON.stringify({
					location_id: locationId,
					sound_level: values.sound,
					lighting_type: values.lighting,
					crowd_level: values.crowd,
					fragrance_level: values.fragrance,
					notes: notes.trim() || null,
				}),
			});
			done = true;
			setTimeout(() => dispatch('submitted'), 1500);
		} catch (e) {
			console.error('report submit failed:', e);
		} finally {
			submitting = false;
		}
	}
</script>

{#if done}
	<div class="done-state" role="status" aria-live="polite">
		<span class="done-icon" aria-hidden="true">✓</span>
		<p>Thanks for reporting. The map has been updated.</p>
	</div>
{:else}
	<form on:submit|preventDefault={submit} novalidate>
		<p class="form-intro">How is it right now? Your report helps others plan their visit.</p>

		{#each fields as [label, field, options]}
			<fieldset>
				<legend>{label}</legend>
				<div class="option-group">
					{#each options as val}
						<label class="option" class:selected={values[field] === val}>
							<input
								type="radio"
								name={field}
								value={val}
								bind:group={values[field]}
								class="sr-only"
							/>
							{fmt(val)}
						</label>
					{/each}
				</div>
			</fieldset>
		{/each}

		<div class="notes-wrap">
			<label for="notes" class="notes-label">Anything else to add? (optional)</label>
			<textarea
				id="notes"
				bind:value={notes}
				placeholder="e.g. construction noise outside, smells from bakery next door…"
				rows="3"
				maxlength="280"
			/>
		</div>

		<button
			type="submit"
			class="submit-btn"
			disabled={!values.sound || !values.lighting || !values.crowd || submitting}
		>
			{submitting ? 'Submitting…' : 'Submit report'}
		</button>
	</form>
{/if}

<style>
	.form-intro {
		font-size: 14px;
		color: var(--text-2);
		margin-bottom: 18px;
		line-height: 1.5;
	}

	fieldset {
		border: none;
		padding: 0;
		margin-bottom: 18px;
	}

	legend {
		font-size: 13px;
		font-weight: 600;
		color: var(--text-3);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 8px;
		display: block;
		width: 100%;
	}

	.option-group {
		display: flex;
		flex-wrap: wrap;
		gap: 7px;
	}

	.option {
		display: flex;
		align-items: center;
		padding: 8px 14px;
		border-radius: var(--radius-pill);
		border: 1.5px solid var(--border);
		font-size: 13px;
		color: var(--text-2);
		cursor: pointer;
		transition: all var(--transition);
		min-height: 40px;
		text-transform: capitalize;
	}

	.option.selected {
		border-color: var(--calm);
		background: var(--calm-light);
		color: var(--calm);
		font-weight: 500;
	}

	.sr-only {
		position: absolute;
		width: 1px; height: 1px;
		overflow: hidden; clip: rect(0,0,0,0);
		white-space: nowrap;
	}

	.notes-wrap { margin-bottom: 18px; }

	.notes-label {
		display: block;
		font-size: 13px;
		font-weight: 600;
		color: var(--text-3);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 8px;
	}

	textarea {
		width: 100%;
		padding: 10px 12px;
		border: 1.5px solid var(--border);
		border-radius: var(--radius-md);
		background: var(--bg);
		color: var(--text-1);
		font-family: var(--font);
		font-size: 14px;
		line-height: 1.5;
		resize: vertical;
		transition: border-color var(--transition);
	}

	textarea:focus {
		outline: none;
		border-color: var(--calm);
	}

	.submit-btn {
		width: 100%;
		height: 50px;
		border-radius: var(--radius-md);
		border: none;
		background: var(--calm);
		color: white;
		font-size: 16px;
		font-weight: 500;
		transition: opacity var(--transition);
	}

	.submit-btn:disabled { opacity: 0.45; cursor: not-allowed; }

	.done-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		padding: 40px 20px;
		text-align: center;
	}

	.done-icon {
		width: 52px; height: 52px;
		border-radius: 50%;
		background: var(--calm-light);
		color: var(--calm);
		font-size: 24px;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.done-state p { font-size: 15px; color: var(--text-2); }
</style>
