// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const styles = readFileSync(join(dirname(fileURLToPath(import.meta.url)), '../src/components/immersive_space.css'), 'utf8');
const periodSelect = '.immersive-space-session .time-lens > select';

function luminance(hex: string): number {
  const [red, green, blue] = hex.slice(1).match(/../g)!.map(component => {
    const value = parseInt(component, 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

function contrast(first: string, second: string): number {
  const levels = [luminance(first), luminance(second)];
  return (Math.max(...levels) + 0.05) / (Math.min(...levels) + 0.05);
}

it('gives the native period picker and its options a matched navy palette with visible focus', () => {
  const stylesheet = document.createElement('style');
  stylesheet.textContent = styles;
  document.head.append(stylesheet);
  try {
    const rules = Array.from(stylesheet.sheet!.cssRules)
      .filter((rule): rule is CSSStyleRule => 'selectorText' in rule);
    const control = rules.find(rule => rule.selectorText === periodSelect)?.style;
    const colors = rules.find(rule =>
      rule.selectorText.split(',').map(selector => selector.trim()).includes(periodSelect + ' option')
    );
    const focus = rules.find(rule => rule.selectorText === periodSelect + ':focus-visible')?.style;
    const recordedAt = rules.find(rule =>
      rule.selectorText === '.immersive-space-session .raw-timeline__entry small'
    )?.style;
    const palette = rules.find(rule =>
      rule.selectorText === '.immersive-space-session' && rule.style.getPropertyValue('--reading')
    )!.style;

    expect(control?.getPropertyValue('color-scheme')).toBe('dark');
    expect(recordedAt?.getPropertyValue('color')).toBe('var(--muted)');
    expect(control?.getPropertyValue('appearance')).toBe('');
    expect(colors?.selectorText.split(',').map(selector => selector.trim())).toContain(periodSelect);
    expect(colors?.style.getPropertyValue('color')).toBe('var(--ink)');
    expect(colors?.style.getPropertyValue('background-color')).toBe('var(--reading)');
    expect(focus?.getPropertyValue('outline')).toBe('2px solid var(--accent)');
    expect(contrast(palette.getPropertyValue('--ink'), palette.getPropertyValue('--reading'))).toBeGreaterThanOrEqual(4.5);
    expect(contrast(palette.getPropertyValue('--muted'), palette.getPropertyValue('--reading'))).toBeGreaterThanOrEqual(4.5);
    expect(contrast(palette.getPropertyValue('--accent'), palette.getPropertyValue('--reading'))).toBeGreaterThanOrEqual(3);
  } finally {
    stylesheet.remove();
  }
});
