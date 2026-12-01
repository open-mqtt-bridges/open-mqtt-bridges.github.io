<template>
  <Layout>
    <template #sidebar-nav-before>
      <div class="bridge-brand">
        <img v-if="theme.bridgeLogo" width="24" height="24" alt="" :src="withBase(theme.bridgeLogo)" />
        <span>{{ site.title }}</span>
      </div>
    </template>
  </Layout>
</template>

<script setup lang="ts">
import { useData, withBase } from 'vitepress';
import DefaultTheme from 'vitepress/theme';

const { Layout } = DefaultTheme;
const { site, theme } = useData();
</script>

<style scoped>
.bridge-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 8px 0 16px;
  font-size: 14px;
  font-weight: 600;
  line-height: 20px;
}

.bridge-brand img {
  flex: none;
  object-fit: contain;
}
</style>
