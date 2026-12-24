<script setup>
import { VButton, VStatus } from '@/components/ui'

defineProps({
  badge: { type: String, default: '' },
  title: { type: String, required: true },
  subtitle: { type: String, default: '' },
  primaryActionLabel: { type: String, default: '' },
  primaryActionIcon: { type: [Object, Function], default: null },
  secondaryActionLabel: { type: String, default: '' },
  secondaryActionIcon: { type: [Object, Function], default: null },
})

const emit = defineEmits(['primary', 'secondary'])
</script>

<template>
  <section class="hero-banner">
    <div class="hero-banner__content">
      <div v-if="badge" class="hero-banner__badge">
        <VStatus tone="orange" size="xs" dot>{{ badge }}</VStatus>
      </div>
      <h2 class="hero-banner__title">{{ title }}</h2>
      <p v-if="subtitle" class="hero-banner__subtitle">{{ subtitle }}</p>
      <div v-if="secondaryActionLabel || primaryActionLabel" class="hero-banner__actions">
        <VButton
          v-if="secondaryActionLabel"
          variant="tertiary"
          size="md"
          :icon="secondaryActionIcon"
          :label="secondaryActionLabel"
          @click="emit('secondary')"
        />
        <VButton
          v-if="primaryActionLabel"
          variant="primary"
          size="md"
          :icon="primaryActionIcon"
          :label="primaryActionLabel"
          @click="emit('primary')"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
.hero-banner {
  position: relative;
  width: 100%;
  display: flex;
  align-items: center;
  padding: 1.2857rem 19.5rem 1.2857rem 1.7143rem;
  min-height: 12.1429rem;
  border-radius: var(--radius-lg);
  background: var(--hero-banner-bg);
  border: 0.0714rem solid var(--hero-banner-border);
  overflow: hidden;
}

.hero-banner::after {
  content: '';
  position: absolute;
  bottom: 0;
  right: 0.5rem;
  width: 17.8571rem;
  height: 11.7857rem;
  background-image: url('/images/icon-home-celebrate.svg');
  background-repeat: no-repeat;
  background-position: right bottom;
  background-size: contain;
  pointer-events: none;
}

.hero-banner__content {
  position: relative;
  z-index: 1;
  max-width: 46rem;
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.hero-banner__badge {
  display: inline-flex;
  align-items: center;
}

.hero-banner__title {
  margin: 0;
  font-size: 1.6429rem;
  line-height: 2.1429rem;
  font-weight: 700;
  color: var(--primary-600);
  letter-spacing: -0.02em;
}

.hero-banner__subtitle {
  margin: 0;
  font-size: 0.9643rem;
  line-height: 1.4286rem;
  font-weight: 500;
  color: var(--hero-banner-subtitle);
  max-width: 40rem;
}

.hero-banner__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.7143rem;
  margin-top: 0.2857rem;
}

@media (max-width: 60rem) {
  .hero-banner {
    padding: 1.2857rem 11.75rem 1.2857rem 1.1429rem;
    min-height: 10.5rem;
  }

  .hero-banner::after {
    width: 10.7143rem;
    height: 8.5714rem;
    right: 0.5rem;
    bottom: 0;
  }

  .hero-banner__title {
    font-size: 1.4286rem;
    line-height: 1.9286rem;
  }

  .hero-banner__subtitle {
    font-size: 0.9286rem;
    line-height: 1.3571rem;
  }
}

@media (max-width: 40rem) {
  .hero-banner {
    padding: 1.1429rem 1rem;
    min-height: auto;
  }

  .hero-banner::after {
    width: 7.5rem;
    height: 6.4286rem;
    top: 0.5rem;
    right: 0.3571rem;
    transform: none;
  }

  .hero-banner__title {
    font-size: 1.2857rem;
    line-height: 1.7143rem;
    max-width: calc(100% - 7rem);
  }

  .hero-banner__subtitle {
    font-size: 0.8571rem;
    line-height: 1.2857rem;
    max-width: 100%;
  }

  .hero-banner__actions {
    width: 100%;
  }
}
</style>
