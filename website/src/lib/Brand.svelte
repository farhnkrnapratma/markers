<!--
SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama

SPDX-License-Identifier: MIT OR Apache-2.0
-->

<script lang="ts">
  let { size = "1.15em", label = "Markers" }: { size?: string; label?: string } =
    $props();
</script>

<span
  class="inline-flex h-full items-center gap-[0.3em] whitespace-nowrap leading-none"
>
  <img
    src="/favicon.svg"
    alt=""
    width="64"
    height="64"
    style="height: {size}; width: auto;"
  />{label}</span
>
