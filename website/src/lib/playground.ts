// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

export interface Settings {
    headingStyle: 'atx' | 'setext';
    linkStyle: 'inline' | 'referenced';
    codeFence: '`' | '~';
    bulletMarker: '-' | '*' | '+';
    baseUrl: string;
    excludeSelectors: string;
    includeSelectors: string;
}

export interface ConversionOptions {
    headingStyle: Settings['headingStyle'];
    linkStyle: Settings['linkStyle'];
    codeFence: Settings['codeFence'];
    bulletMarker: Settings['bulletMarker'];
    baseUrl?: string;
    excludeSelectors?: string[];
    includeSelectors?: string[];
}

export type Outcome =
    { ok: true; markdown: string; summary: string } | { ok: false; message: string };

export const defaultSettings: Settings = {
    headingStyle: 'atx',
    linkStyle: 'inline',
    codeFence: '`',
    bulletMarker: '-',
    baseUrl: '',
    excludeSelectors: '',
    includeSelectors: ''
};

export function encodeSource(text: string): string {
    let binary = '';
    for (const byte of new TextEncoder().encode(text)) binary += String.fromCharCode(byte);
    return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

export function decodeSource(value: string): string {
    const bytes = Uint8Array.from(atob(value.replace(/-/g, '+').replace(/_/g, '/')), c =>
        c.charCodeAt(0)
    );
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
}

export function sharedSource(hash: string): string | null {
    const code = new URLSearchParams(hash.replace(/^#/, '')).get('code');
    return code === null ? null : decodeSource(code);
}

function selectors(list: string): string[] | undefined {
    const items = list
        .split(',')
        .map(item => item.trim())
        .filter(Boolean);
    return items.length ? items : undefined;
}

export function conversionOptions(settings: Settings): ConversionOptions {
    const { baseUrl, excludeSelectors, includeSelectors, ...styles } = settings;
    const options: ConversionOptions = { ...styles };
    if (baseUrl.trim()) options.baseUrl = baseUrl.trim();
    const exclude = selectors(excludeSelectors);
    if (exclude) options.excludeSelectors = exclude;
    const include = selectors(includeSelectors);
    if (include) options.includeSelectors = include;
    return options;
}

export function runConvert(
    convert: (html: string, options: ConversionOptions) => string,
    html: string,
    settings: Settings,
    now: () => number = () => performance.now()
): Outcome {
    const started = now();
    try {
        const markdown = convert(html, conversionOptions(settings));
        const elapsed = now() - started;
        return {
            ok: true,
            markdown,
            summary: `${html.length.toLocaleString('en')} → ${markdown.length.toLocaleString('en')} characters · ${elapsed.toFixed(1)} ms`
        };
    } catch (error) {
        return { ok: false, message: error instanceof Error ? error.message : String(error) };
    }
}
