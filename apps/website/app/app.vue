<template>
  <UApp>
    <a href="#main" class="skip-link">Skip to content</a>
    <UHeader
      :toggle="false"
      :ui="{ container: 'page-width max-sm:gap-1 max-sm:px-2', left: 'max-sm:min-w-0', center: 'flex' }"
    >
      <template #left>
        <NuxtLink to="/" class="brand" aria-label="Open MQTT Bridges home">
          <img src="/assets/logo.svg" width="36" height="36" alt="" class="shrink-0" />
          <span class="max-sm:whitespace-normal">Open MQTT Bridges</span>
        </NuxtLink>
      </template>
      <nav class="flex items-center gap-7 text-sm text-muted" aria-label="Main navigation">
        <UDropdownMenu :items="bridgeMenu" :external-icon="false" :ui="{ content: 'min-w-40' }">
          <UButton label="Bridges" trailing-icon="i-lucide-chevron-down" color="neutral" variant="ghost" size="sm" />
        </UDropdownMenu>
        <NuxtLink to="/#contribute" class="hidden hover:text-highlighted lg:inline">Contribute</NuxtLink>
      </nav>
      <template #right>
        <UColorModeButton />
        <UButton
          to="https://github.com/open-mqtt-bridges"
          icon="i-lucide-github"
          color="neutral"
          variant="ghost"
          aria-label="Open MQTT Bridges on GitHub"
        />
      </template>
    </UHeader>
    <UMain id="main" tabindex="-1">
      <NuxtPage />
    </UMain>
    <UFooter class="border-t border-default" :ui="{ container: 'page-width' }">
      <template #top>
        <UContainer class="page-width flex flex-col justify-between gap-8 py-10 sm:flex-row">
          <div>
            <NuxtLink to="/" class="brand text-base">Open MQTT Bridges</NuxtLink>
            <p class="mt-3 text-sm text-muted">Independent projects. Shared protocol.</p>
            <UButton
              to="https://buymeacoffee.com/tobiaswaelde"
              icon="i-lucide-coffee"
              label="Buy me a coffee"
              size="sm"
              class="mt-4 bg-[#ffdd00] text-[#1b1b1b] hover:bg-[#f3ce00]"
              aria-label="Support Tobias Wälde on Buy Me a Coffee"
            />
          </div>
          <nav class="grid grid-cols-2 gap-x-8 gap-y-3 text-sm text-muted" aria-label="Footer navigation">
            <NuxtLink to="/#bridges">Bridge directory</NuxtLink>
            <a href="https://github.com/open-mqtt-bridges/open-mqtt-bridges.github.io">Website source</a>
            <NuxtLink to="/imprint">Imprint</NuxtLink>
            <NuxtLink to="/privacy-policy">Privacy policy</NuxtLink>
            <a href="https://github.com/open-mqtt-bridges/.github/blob/main/SECURITY.md">Security</a>
            <a href="https://github.com/open-mqtt-bridges/.github/blob/main/CONTRIBUTING.md">Contribute</a>
          </nav>
        </UContainer>
      </template>
      <template #left>
        <p class="text-xs text-muted">
          Built with Nuxt UI. Made for your infrastructure.
          <a href="https://tobiaswaelde.com" class="ml-3 hover:text-primary">By Tobias Wälde</a>
        </p>
      </template>
      <template #right>
        <a
          class="font-mono text-xs text-muted hover:text-primary"
          aria-label="Website deployment version"
          :href="commitUrl"
          :data-site-version="siteVersion"
        >
          {{ siteVersion }}
        </a>
      </template>
    </UFooter>
  </UApp>
</template>

<script setup lang="ts">
import catalog from '../../../bridges.json';

const bridgeMenu = [
  [{ label: 'All bridges', to: '/#bridges' }],
  catalog.map(({ name, documentation }) => ({ label: name, to: documentation })),
];

const { siteVersion, siteCommit } = useRuntimeConfig().public;
const commitUrl = siteCommit
  ? `https://github.com/open-mqtt-bridges/open-mqtt-bridges.github.io/commit/${siteCommit}`
  : 'https://github.com/open-mqtt-bridges/open-mqtt-bridges.github.io';
</script>
