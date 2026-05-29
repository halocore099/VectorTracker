import { describe, it, expect } from 'vitest';
import { agentSlug, agentPortraitUrl, agentColor } from './agent';

describe('agentSlug', () => {
  it('lowercases and strips non-alphanumeric', () => expect(agentSlug('KAY/O')).toBe('kayo'));
  it('handles normal name', () => expect(agentSlug('Jett')).toBe('jett'));
  it('handles empty string', () => expect(agentSlug('')).toBe(''));
});

describe('agentPortraitUrl', () => {
  it('returns CDN URL for known agent', () =>
    expect(agentPortraitUrl('Jett')).toMatch(/^https:\/\/media\.valorant-api\.com/));
  it('returns null for unknown agent', () =>
    expect(agentPortraitUrl('Unknown')).toBeNull());
});

describe('agentColor', () => {
  it('returns a hex color string', () =>
    expect(agentColor('Jett')).toMatch(/^#[0-9a-f]{6}$/i));
  it('is deterministic — same input gives same output', () =>
    expect(agentColor('Sage')).toBe(agentColor('Sage')));
  it('different agents get different colors (Jett vs Sage)', () =>
    expect(agentColor('Jett')).not.toBe(agentColor('Sage')));
});
