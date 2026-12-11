<script lang="ts">
  // A small, consistent line-icon set (24px grid, 1.75 stroke).
  let { name, size = 18 }: { name: string; size?: number } = $props();
  const paths: Record<string, string> = {
    shield: 'M12 3l7 3v5c0 4.5-3 8.2-7 10-4-1.8-7-5.5-7-10V6l7-3z M9 12l2 2 4-4',
    settings: 'M12 15.5a3.5 3.5 0 100-7 3.5 3.5 0 000 7z M19.4 13a7.6 7.6 0 000-2l2-1.6-2-3.4-2.4 1a7.4 7.4 0 00-1.7-1L15 3.5h-4l-.4 2.5a7.4 7.4 0 00-1.7 1l-2.4-1-2 3.4L6.6 11a7.6 7.6 0 000 2l-2 1.6 2 3.4 2.4-1c.5.4 1.1.8 1.7 1l.4 2.5h4l.4-2.5c.6-.2 1.2-.6 1.7-1l2.4 1 2-3.4z',
    chart: 'M4 20V10 M10 20V4 M16 20v-7 M22 20H2',
    drafts: 'M6 3h9l4 4v14H6z M14 3v5h5 M9 13h7 M9 17h5',
    sparkle: 'M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z M19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z',
    check: 'M5 12.5l4.5 4.5L19 7.5',
    x: 'M6 6l12 12 M18 6L6 18',
    plus: 'M12 5v14 M5 12h14',
    trash: 'M4 7h16 M10 11v6 M14 11v6 M6 7l1 13h10l1-13 M9 7V4h6v3',
    copy: 'M9 9h11v11H9z M5 15H4V4h11v1',
    undo: 'M9 14L4 9l5-5 M4 9h11a5 5 0 010 10h-3',
    chevron: 'M6 9l6 6 6-6',
    open: 'M4 6h6l2 2h8v11H4z',
    save: 'M5 4h11l3 3v13H5z M8 4v5h7V4 M8 20v-6h8v6',
    globe: 'M12 21a9 9 0 100-18 9 9 0 000 18z M3 12h18 M12 3c2.5 2.5 3.5 5.5 3.5 9s-1 6.5-3.5 9c-2.5-2.5-3.5-5.5-3.5-9s1-6.5 3.5-9z',
    book: 'M4 5a2 2 0 012-2h13v16H6a2 2 0 00-2 2z M4 21V5',
    alert: 'M12 4l9 16H3z M12 10v4 M12 17.5v.5',
    stop: 'M7 7h10v10H7z',
    download: 'M12 4v11 M7 10l5 5 5-5 M5 20h14',
    cpu: 'M8 8h8v8H8z M5 5h14v14H5z M9 2v3 M15 2v3 M9 19v3 M15 19v3 M2 9h3 M2 15h3 M19 9h3 M19 15h3',
    info: 'M12 21a9 9 0 100-18 9 9 0 000 18z M12 11v6 M12 7.5v.5',
  };
</script>

<svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={paths[name] ?? ''} />
</svg>
