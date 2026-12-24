<!--
SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama

SPDX-License-Identifier: MIT OR Apache-2.0
-->

<script lang="ts">
    import Dropdown from '@farhnkrnapratma/docs-ui/components/Dropdown.svelte';
    import IconButton from '@farhnkrnapratma/docs-ui/components/IconButton.svelte';
    import Input from '@farhnkrnapratma/docs-ui/components/Input.svelte';
    import PlaygroundShell from '@farhnkrnapratma/docs-ui/layout/PlaygroundShell.svelte';
    import { Copy, Link } from '@lucide/svelte';
    import { replaceState } from '$app/navigation';
    import CodeEditor from '@mdrs/editor/CodeEditor.svelte';
    import { onMount } from 'svelte';
    import Brand from '#lib/Brand.svelte';
    import {
        type ConversionOptions,
        defaultSettings,
        encodeSource,
        runConvert,
        type Settings,
        sharedSource
    } from '#lib/playground.ts';
    import { pageTitle, siteName, siteUrl } from '#lib/site.ts';
    import example from '../../../content/playground.html?raw';

    type Engine = { convert: (html: string, options: ConversionOptions) => string };

    let engine = $state<Engine>();
    let loadError = $state('');
    let code = $state(example.trimEnd());
    let settings = $state<Settings>({ ...defaultSettings });
    let markdown = $state('');
    let summary = $state('');
    let failure = $state('');
    let notice = $state('');

    onMount(() => {
        try {
            code = sharedSource(location.hash) ?? code;
        } catch {
            notice = 'The shared link could not be read.';
        }
        import('@farhnkrnapratma/markers/lazy')
            .then(async lib => {
                await lib.load();
                engine = lib as unknown as Engine;
            })
            .catch((error: unknown) => {
                loadError = error instanceof Error ? error.message : String(error);
            });
    });

    $effect(() => {
        const lib = engine;
        if (!lib) return;
        const html = code;
        const current = { ...settings };
        const timer = setTimeout(() => {
            const outcome = runConvert(lib.convert, html, current);
            if (outcome.ok) {
                markdown = outcome.markdown;
                summary = outcome.summary;
                failure = '';
            } else {
                failure = outcome.message;
            }
            replaceState(`#code=${encodeSource(html)}`, {});
        }, 120);
        return () => clearTimeout(timer);
    });

    function flash(text: string) {
        notice = text;
        setTimeout(() => (notice = ''), 1500);
    }

    async function copy(text: string, done: string) {
        try {
            await navigator.clipboard.writeText(text);
            flash(done);
        } catch {
            flash('Copying is not allowed here.');
        }
    }

</script>

<svelte:head>
    <title>{pageTitle('Playground')}</title>
    <meta
        name="description"
        content="Convert HTML to clean Markdown in the browser with Markers." />
    <link
        rel="canonical"
        href="{siteUrl}/playground" />
</svelte:head>

<PlaygroundShell
    homeLabel="{siteName} home"
    title="{siteName} playground"
    sourceLabel="HTML"
    outputLabel="Markdown"
    storageKey="markers-playground-split">
    {#snippet brand()}<Brand size="1.6em" />{/snippet}
    {#snippet options()}
        <div class="grid grid-cols-2 gap-2">
            <Dropdown
                label="Headings"
                size="sm"
                fullWidth
                options={[{ value: 'atx', label: 'ATX (#)' }, { value: 'setext', label: 'Setext' }]}
                bind:value={settings.headingStyle} />
            <Dropdown
                label="Links"
                size="sm"
                fullWidth
                options={[{ value: 'inline', label: 'Inline' }, { value: 'referenced', label: 'Referenced' }]}
                bind:value={settings.linkStyle} />
            <Dropdown
                label="Fence"
                size="sm"
                fullWidth
                options={[{ value: '`', label: '```' }, { value: '~', label: '~~~' }]}
                bind:value={settings.codeFence} />
            <Dropdown
                label="Bullet"
                size="sm"
                fullWidth
                options={[{ value: '-', label: '-' }, { value: '*', label: '*' }, { value: '+', label: '+' }]}
                bind:value={settings.bulletMarker} />
        </div>
        <Input
            variant="floating"
            type="url"
            label="Base URL"
            placeholder="https://example.com/"
            bind:value={settings.baseUrl} />
        <Input
            variant="floating"
            label="Exclude"
            placeholder="footer, .ads"
            title="Comma-separated CSS selectors"
            bind:value={settings.excludeSelectors} />
        <Input
            variant="floating"
            label="Include"
            placeholder="nav"
            title="Comma-separated CSS selectors"
            bind:value={settings.includeSelectors} />
    {/snippet}
    {#snippet actions()}
        <IconButton
            ariaLabel="Copy link"
            tooltip="Copy link"
            tooltipPlacement="bottom"
            onclick={() => copy(location.href, 'Link copied')}>
            <Link class="size-4" />
        </IconButton>
    {/snippet}
    {#snippet outputActions()}
        <IconButton
            ariaLabel="Copy Markdown"
            tooltip="Copy Markdown"
            tooltipPlacement="bottom"
            tooltipAlign="right"
            variant="ghost"
            size="xs"
            disabled={!markdown}
            onclick={() => copy(markdown, 'Markdown copied')}>
            <Copy class="size-3.5" />
        </IconButton>
    {/snippet}
    {#snippet source()}
        <CodeEditor
            bind:value={code}
            language="xml"
            label="HTML source" />
    {/snippet}
    {#snippet output()}
        <CodeEditor
            value={markdown}
            language="mdrs"
            label="Markdown output"
            readonly
            wrap
            status={false} />
    {/snippet}
    {#snippet status()}
        <p class="truncate">
            {notice || (engine ? summary : loadError || 'Loading the converter…')}
        </p>
        {#if failure}
            <p class="text-fg-danger">{failure}</p>
        {/if}
    {/snippet}
</PlaygroundShell>
