export type Tier =
  | 'Iron' | 'Bronze' | 'Silver' | 'Gold' | 'Platinum'
  | 'Diamond' | 'Ascendant' | 'Immortal' | 'Radiant' | 'Unranked';

export const TIER_COLORS: Record<Tier, string> = {
  Iron:      '#7a7a8c',
  Bronze:    '#c47b44',
  Silver:    '#a8b5c0',
  Gold:      '#ffd700',
  Platinum:  '#25c8cf',
  Diamond:   '#a78bfa',
  Ascendant: '#00c897',
  Immortal:  '#ff4655',
  Radiant:   '#fffde7',
  Unranked:  '#555566',
};

const TIER_ORDER: Tier[] = [
  'Radiant', 'Immortal', 'Ascendant', 'Diamond',
  'Platinum', 'Gold', 'Silver', 'Bronze', 'Iron', 'Unranked',
];

export function tierFromRank(rank: string): Tier {
  return TIER_ORDER.find((t) => rank.startsWith(t)) ?? 'Unranked';
}

export function colorFromRank(rank: string): string {
  return TIER_COLORS[tierFromRank(rank)];
}
