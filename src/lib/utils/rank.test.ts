import { describe, it, expect } from 'vitest';
import { tierFromRank, colorFromRank, TIER_COLORS } from './rank';

describe('tierFromRank', () => {
  it('detects Gold 2', () => expect(tierFromRank('Gold 2')).toBe('Gold'));
  it('detects Immortal 1', () => expect(tierFromRank('Immortal 1')).toBe('Immortal'));
  it('detects Radiant', () => expect(tierFromRank('Radiant')).toBe('Radiant'));
  it('does not confuse Diamond with other tiers', () => expect(tierFromRank('Diamond 3')).toBe('Diamond'));
  it('falls back to Unranked for unknown', () => expect(tierFromRank('???')).toBe('Unranked'));
  it('falls back to Unranked for empty string', () => expect(tierFromRank('')).toBe('Unranked'));
});

describe('colorFromRank', () => {
  it('returns correct hex color for Gold', () => expect(colorFromRank('Gold 1')).toBe(TIER_COLORS.Gold));
  it('returns Unranked color for empty string', () => expect(colorFromRank('')).toBe(TIER_COLORS.Unranked));
});
