<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import type { Snippet } from 'svelte';

  interface Position { x: number; y: number; }
  type Layout = Record<string, Position>;

  interface Props {
    previewMode?: boolean;
    children?: Snippet<[{ getPosition: (id: string) => Position; startDrag: (id: string, e: MouseEvent) => void; previewMode: boolean }]>;
  }

  let { previewMode = false, children }: Props = $props();

  let layout: Layout = $state({});
  let dragging: string | null = $state(null);
  let dragOffset = $state({ x: 0, y: 0 });

  onMount(async () => {
    try {
      layout = await invoke('load_layout_cmd');
    } catch {
      layout = {};
    }
  });

  function getPosition(id: string): Position {
    return layout[id] ?? { x: 0, y: 0 };
  }

  function startDrag(id: string, e: MouseEvent) {
    if (!previewMode) return;
    dragging = id;
    const pos = layout[id] ?? { x: 0, y: 0 };
    dragOffset = { x: e.clientX - pos.x, y: e.clientY - pos.y };
  }

  function onMouseMove(e: MouseEvent) {
    if (!dragging) return;
    layout = { ...layout, [dragging]: { x: e.clientX - dragOffset.x, y: e.clientY - dragOffset.y } };
  }

  async function stopDrag() {
    if (!dragging) return;
    dragging = null;
    await invoke('save_layout_cmd', { layout });
  }
</script>

<svelte:window onmousemove={onMouseMove} onmouseup={stopDrag} />

{@render children?.({ getPosition, startDrag, previewMode })}
