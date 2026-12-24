// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import { describe, expect, test } from 'bun:test';
import { convert } from '@farhnkrnapratma/markers';
import {
    conversionOptions,
    decodeSource,
    defaultSettings,
    encodeSource,
    runConvert,
    sharedSource
} from '../src/lib/playground.ts';

const clock = () => {
    let tick = 0;
    return () => (tick += 2.5);
};

describe('shared links', () => {
    test('round-trip Unicode source text through URL-safe base64', () => {
        const text = '<p>héllo ✓ <a href="?a=1&b=2">x</a></p>';
        const encoded = encodeSource(text);
        expect(encoded).not.toMatch(/[+/=]/);
        expect(decodeSource(encoded)).toBe(text);
        expect(sharedSource(`#code=${encoded}`)).toBe(text);
        expect(sharedSource('#other=1')).toBeNull();
        expect(sharedSource('')).toBeNull();
    });

    test('reject text that is not base64 or not UTF-8', () => {
        expect(() => sharedSource('#code=%%%')).toThrow();
        expect(() => decodeSource(btoa('\xff\xfe'))).toThrow();
    });
});

describe('conversion options', () => {
    test('send only the options that are set', () => {
        expect(conversionOptions(defaultSettings)).toEqual({
            headingStyle: 'atx',
            linkStyle: 'inline',
            codeFence: '`',
            bulletMarker: '-'
        });
        expect(
            conversionOptions({
                ...defaultSettings,
                baseUrl: ' https://example.com/ ',
                excludeSelectors: 'footer, , .ads',
                includeSelectors: 'nav'
            })
        ).toMatchObject({
            baseUrl: 'https://example.com/',
            excludeSelectors: ['footer', '.ads'],
            includeSelectors: ['nav']
        });
    });
});

describe('runConvert', () => {
    test('converts with the native binding and summarizes the sizes', () => {
        const outcome = runConvert(
            convert,
            '<h1>Hi</h1><a href="/x">x</a>',
            { ...defaultSettings, headingStyle: 'setext', baseUrl: 'https://example.com/' },
            clock()
        );
        expect(outcome).toEqual({
            ok: true,
            markdown: 'Hi\n==\n\n[x](https://example.com/x)',
            summary: '29 → 33 characters · 2.5 ms'
        });
    });

    test('reports invalid selectors and plain throws', () => {
        const outcome = runConvert(convert, '<p>x</p>', {
            ...defaultSettings,
            excludeSelectors: '[['
        });
        expect(outcome.ok).toBe(false);
        expect(
            runConvert(
                () => {
                    throw 'boom';
                },
                'x',
                defaultSettings
            )
        ).toEqual({ ok: false, message: 'boom' });
    });
});
