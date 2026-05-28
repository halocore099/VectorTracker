<script lang="ts">
  interface Props {
    href: string;
    label: string;
    icon: string;
    active?: boolean;
    badge?: string;
    collapsed?: boolean;
  }

  let { href, label, icon, active = false, badge, collapsed = false }: Props = $props();
</script>

<a {href} class="nav-item interactive" class:active class:collapsed title={collapsed ? label : undefined}>
  <span class="icon">{icon}</span>
  {#if !collapsed}
    <span class="label">{label}</span>
    {#if badge}<span class="badge">{badge}</span>{/if}
  {/if}
</a>

<style>
  .nav-item {
    display: flex;
    align-items: center;
    gap: var(--vt-space-3);
    padding: var(--vt-space-2) var(--vt-space-3);
    border-radius: var(--vt-radius);
    text-decoration: none;
    color: var(--vt-text-muted);
    font-size: 13px;
    font-weight: 500;
    transition: background 0.15s, color 0.15s;
    position: relative;
  }
  .nav-item:hover { background: var(--vt-bg-3); color: var(--vt-text); }
  .nav-item.active { background: var(--vt-bg-3); color: var(--vt-text); }
  .nav-item.active::before {
    content: '';
    position: absolute;
    left: 0;
    top: 50%;
    transform: translateY(-50%);
    width: 3px;
    height: 18px;
    background: var(--vt-accent);
    border-radius: 0 2px 2px 0;
  }
  .nav-item.collapsed { justify-content: center; padding: var(--vt-space-2); }

  .icon { font-size: 16px; width: 20px; text-align: center; flex-shrink: 0; }
  .label { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .badge {
    font-size: 10px;
    background: var(--vt-accent);
    color: #fff;
    padding: 1px 5px;
    border-radius: 10px;
    font-weight: 700;
  }
</style>
