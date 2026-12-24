<script lang="ts">
  /** "One moment." Breathes in place; nothing slides back and forth. */
</script>

<span aria-hidden="true"><i></i><i></i><i></i></span>

<style>
  span { display: inline-flex; gap: 7px; }
  i { width: 7px; height: 7px; border-radius: 50%; background: var(--orange); animation: breathe 1.5s ease-in-out infinite; }
  i:nth-child(2) { animation-delay: 0.18s; }
  i:nth-child(3) { animation-delay: 0.36s; }
  @keyframes breathe { 0%, 70%, 100% { opacity: 0.22; } 35% { opacity: 1; } }
  @media (prefers-reduced-motion: reduce) { i { animation: none; opacity: 0.6; } }
</style>
