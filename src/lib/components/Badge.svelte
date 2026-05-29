<script lang="ts">
  import { colorFromRank } from '$lib/utils/rank';

  interface Props {
    rank: string;
  }

  let { rank = 'Unranked' }: Props = $props();

  const color = $derived(colorFromRank(rank));

  function abbrev(r: string): string {
    if (r === 'Radiant') return 'RR';
    if (r === 'Unranked') return '—';
    const parts = r.split(' ');
    return parts.length >= 2
      ? parts[0].slice(0, 2).toUpperCase() + parts[1]
      : r.slice(0, 3).toUpperCase();
  }

  function hexAlpha(hex: string, a: number): string {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return `rgba(${r},${g},${b},${a})`;
  }

  const bg = $derived(hexAlpha(color, 0.12));
  const border = $derived(hexAlpha(color, 0.35));
</script>

<span class="badge" style="color:{color}; background:{bg}; border-color:{border}">
  <span class="dot" style="background:{color}"></span>
  {abbrev(rank)}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px;
    border: 1px solid;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.04em;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }
</style>
