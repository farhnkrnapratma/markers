// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import pages from '../src/lib/generated/pages.json' with { type: 'json' };

const paths = ['/', '/playground', ...pages.docs.map(page => `/docs/${page.slug}`)];

for (const path of paths) {
    test(`${path} has no accessibility violations or console errors`, async ({ page }) => {
        const errors: string[] = [];
        page.on('console', message => {
            if (message.type() === 'error') errors.push(message.text());
        });
        page.on('pageerror', error => errors.push(error.message));
        await page.goto(path);
        await page.waitForLoadState('networkidle');
        await expect(page.locator('#main, main').first()).toBeVisible();
        const { violations } = await new AxeBuilder({ page })
            .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
            .analyze();
        expect(
            violations.map(({ id, nodes }) => `${id}: ${nodes.map(node => node.target).join(', ')}`)
        ).toEqual([]);
        expect(errors).toEqual([]);
    });
}

test('docs pages render diagrams and link between each other', async ({ page }) => {
    await page.goto('/docs/api');
    await expect(page.getByRole('navigation', { name: 'Documentation' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'API', exact: true }).first()).toHaveAttribute(
        'aria-current',
        'page'
    );
    await page.goto('/');
    await expect(page.locator('svg.pelers').first()).toBeVisible();
});

test('the playground converts as you type, applies options and shares links', async ({ page }) => {
    await page.goto('/playground');
    const editor = page.getByRole('textbox', { name: 'HTML source' });
    const output = page.locator('textarea[aria-label="Markdown output"]');
    await expect(output).toHaveValue(/# Release notes/);
    await expect(output).not.toHaveValue(/javascript:|track\(\)|Blog/);
    await editor.fill('<h2>Hi</h2><p><a href="/x">x</a></p>');
    await expect(output).toHaveValue('## Hi\n\n[x](/x)');
    const options = async () => {
        if (!(await page.getByLabel('Base URL').isVisible()))
            await page.getByRole('button', { name: 'Options' }).click();
    };
    await options();
    await page.getByLabel('Base URL').fill('https://example.com/');
    await expect(output).toHaveValue('## Hi\n\n[x](https://example.com/x)');
    await page.getByRole('button', { name: /Headings/ }).click();
    await page.getByRole('option', { name: 'Setext' }).click();
    await expect(output).toHaveValue(/^Hi\n--/);
    await expect(page).toHaveURL(/#code=/);
    const shared = page.url();
    await page.goto('about:blank');
    await page.goto(shared);
    await expect(page.getByRole('textbox', { name: 'HTML source' })).toHaveValue(
        '<h2>Hi</h2><p><a href="/x">x</a></p>'
    );
    await options();
    await page.getByLabel('Exclude').fill('[[');
    await expect(page.getByRole('status')).toContainText(/selector|invalid|parse/i);
});
