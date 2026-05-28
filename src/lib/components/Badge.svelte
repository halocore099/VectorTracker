<script lang="ts">
  interface Props {
    rank: string;
  }

  let { rank }: Props = $props();

  const TIER_COLORS: Record<string, string> = {
    Iron: '#8b7355',
    Bronze: '#a0522d',
    Silver: '#9aa0b0',
    Gold: '#facc15',
    Platinum: '#4dd1e7',
    Diamond: '#b47fef',
    Ascendant: '#4ade80',
    Immortal: '#f87171',
    Radiant: '#ffe566',
    Unranked: '#555566',
  };

  const tier = $derived(
    Object.keys(TIER_COLORS).find((t) => rank.startsWith(t)) ?? 'Unranked'
  );
  const color = $derived(TIER_COLORS[tier]);
</script>

<span class="badge" style="color:{color}; border-color:{color}33">{rank || 'Unranked'}</span>

<style>
  .badge {
    display: inline-block;
    padding: 2px 7px;
    border: 1px solid;
    border-radius: 3px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.03em;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
</style>
