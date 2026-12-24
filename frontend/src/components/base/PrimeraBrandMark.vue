<script setup>
defineProps({
  size: {
    type: String,
    default: 'md',
    validator: (v) => ['sm', 'md'].includes(v),
  },
})
</script>

<template>
  <span class="pl-mark" :class="`pl-mark--${size}`" aria-hidden="true">
    <svg class="pl-svg" viewBox="0 0 36 36" fill="none">
      <!-- Interlocked White P -->
      <path
        d="M5.5 28.5V11.2H12.4C15.9 11.2 18.2 13.4 18.2 16.7C18.2 20 15.9 22.2 12.4 22.2H8.8V28.5H5.5ZM8.8 19.3H12.1C13.8 19.3 14.9 18.3 14.9 16.7C14.9 15.1 13.8 14.1 12.1 14.1H8.8V19.3Z"
        fill="var(--color-white)"
      />
      <!-- Interlocked White R with crisp separation -->
      <path
        d="M15.4 28.5V23.4C17.8 22.1 19.4 19.6 19.4 16.7C19.4 14.5 18.5 12.5 17 11.2H22.1C25.6 11.2 27.9 13.3 27.9 16.5C27.9 19 26.4 20.9 23.9 21.6L29.1 28.5H25L20.3 22H18.7V28.5H15.4ZM19 19.2H21.8C23.5 19.2 24.6 18.2 24.6 16.6C24.6 15 23.5 14 21.8 14H19V19.2Z"
        fill="var(--color-white)"
      />
      <!-- Fresh Mint Leaf Accent -->
      <path
        d="M23.6 10.9C23.1 7.6 25.4 5.2 29.8 4.8C30.1 8.8 27.8 11.3 23.6 10.9Z"
        fill="var(--emerald-300)"
      />
      <path
        d="M24.2 10.3C25.4 8.9 26.8 7.7 28.2 6.8"
        stroke="var(--emerald-800)"
        stroke-width="1.15"
        stroke-linecap="round"
      />
    </svg>
  </span>
</template>

<style scoped>
.pl-mark {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  background: var(--brand-primary, var(--emerald-800));
  border: 0.0714rem solid var(--alpha-white-22);
  box-shadow: 0 0.2143rem 0.5714rem var(--alpha-ink-12);
}

.pl-mark--md {
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: 0.7857rem;
}

.pl-mark--sm {
  width: 1.8571rem;
  height: 1.8571rem;
  border-radius: 0.5rem;
}

.pl-svg {
  width: 100%;
  height: 100%;
  display: block;
}
</style>
