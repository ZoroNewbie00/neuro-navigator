<script lang="ts">
	export let score: number;
	export let size: 'sm' | 'md' | 'lg' = 'md';

	function color(s: number) {
		if (s <= 25) return '#5A8A6A';
		if (s <= 45) return '#7AAE82';
		if (s <= 65) return '#C4923A';
		return '#B05050';
	}

	function label(s: number) {
		if (s <= 25) return 'Very calm';
		if (s <= 45) return 'Calm';
		if (s <= 65) return 'Moderate';
		return 'Busy';
	}

	$: c = color(score);
	$: l = label(score);
</script>

<span
	class="badge size-{size}"
	style="color: {c}; background: {c}1a; border-color: {c}33"
	aria-label="Sensory score {score} out of 100 — {l}"
	role="img"
>
	{score}
</span>

<style>
	.badge {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		font-weight: 700;
		border-radius: var(--radius-sm);
		border: 1px solid;
		line-height: 1;
		flex-shrink: 0;
	}

	.size-sm { font-size: 13px; padding: 3px 7px; }
	.size-md { font-size: 16px; padding: 5px 10px; }
	.size-lg { font-size: 22px; padding: 8px 14px; }
</style>
