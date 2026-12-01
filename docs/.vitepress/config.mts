import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { defineConfig } from 'vitepress';
import { withMermaid } from 'vitepress-plugin-mermaid';
import catalog from '../../bridges.json';

const bridge = catalog.find(({ slug, archived }) => slug === process.env.GUIDE && !archived);
if (!bridge) throw new Error('Select an active bridge with pnpm --dir docs dev <slug>.');
const { slug, name, repository } = bridge;
const folder = `bridges/${slug}`;
const directoryLink = '/#bridges';
const inlineWebsiteLogo = (path: string) =>
  `data:image/svg+xml;base64,${readFileSync(new URL(`../../apps/website/public${path}`, import.meta.url)).toString('base64')}`;
const bridgeLogo = existsSync(`${folder}/public/logo.svg`)
  ? '/logo.svg'
  : bridge.logo && inlineWebsiteLogo(bridge.logo);
const pages = readdirSync(folder).filter((file) => file.endsWith('.md'));
const topics = [
  'getting-started',
  'configuration',
  'mqtt',
  'topic-contract',
  'deployment',
  'development',
  'authentication',
  'operations',
  'troubleshooting',
];
const labels = { mqtt: 'MQTT contract', 'topic-contract': 'MQTT contract' };
// The Guide navbar link already points to the bridge landing page.
const sidebar = [...new Set([...topics, ...pages.map((file) => file.slice(0, -3))])]
  .filter((page) => page !== 'index' && pages.includes(`${page}.md`))
  .map((page) => ({
    text: labels[page] ?? (page[0].toUpperCase() + page.slice(1)).replaceAll('-', ' '),
    link: `/${page}`,
  }));
const config = defineConfig({
  title: `${name} MQTT Bridge`,
  description: bridge.description,
  base: `/${slug}/`,
  srcDir: folder,
  outDir: `../.output/guides/${slug}`,
  cleanUrls: true,
  lastUpdated: true,
  transformPageData({ frontmatter }) {
    if (bridgeLogo && frontmatter.layout === 'home' && frontmatter.hero && !frontmatter.hero.image) {
      frontmatter.hero.image = { src: bridgeLogo, alt: `${name} MQTT Bridge logo` };
    }
  },
  themeConfig: {
    siteTitle: 'Open MQTT Bridges',
    logo: inlineWebsiteLogo('/assets/logo.svg'),
    logoLink: { link: directoryLink, target: '_self' },
    bridgeLogo,
    outline: { level: 'deep', label: 'On this page' },
    nav: [
      { text: 'Guide', link: '/' },
      {
        text: 'Bridges',
        items: [
          { text: 'All bridges', link: 'https://open-mqtt-bridges.github.io/#bridges', target: '_self', noIcon: true },
          ...catalog.map(({ slug: bridgeSlug, name, documentation, documentationType }) => ({
            text: name,
            link: bridgeSlug === slug ? '/' : documentation,
            ...(documentationType === 'site' && bridgeSlug !== slug ? { target: '_self', noIcon: true } : {}),
          })),
        ],
      },
    ],
    sidebar,
    search: { provider: 'local' },
    editLink: {
      pattern: `https://github.com/open-mqtt-bridges/open-mqtt-bridges.github.io/edit/main/docs/${folder}/:path`,
    },
    socialLinks: [{ icon: 'github', link: repository }],
  },
});
export default slug === 'modbus' ? withMermaid(config) : config;
