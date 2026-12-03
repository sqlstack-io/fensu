import { defineConfig } from 'astro/config';
import { unified } from '@astrojs/markdown-remark';
import starlight from '@astrojs/starlight';
import { pluginLineNumbers } from '@expressive-code/plugin-line-numbers';
import starlightLlmsTxt from 'starlight-llms-txt';
import { sidebar, redirects } from './src/navigation.mjs';
import { fensuDark, fensuLight } from './src/code-themes.mjs';
import mintlifyContent from './src/mintlify-content.mjs';
import fingerprintAssets from './src/fingerprint-assets.mjs';

export default defineConfig({
  site: 'https://fensu.io',
  redirects,
  markdown: { processor: unified({ remarkPlugins: [mintlifyContent] }) },
  integrations: [starlight({
    title: 'Fensu',
    description: 'Executable architecture rules for Python, Rust, TypeScript and Svelte repositories.',
    logo: { light: './src/assets/logo-light.png', dark: './src/assets/logo-dark.png', replacesTitle: true },
    favicon: '/assets/icon-light.png',
    head: [
      // Fetch the fonts with the page, so text doesn't paint in a fallback and then swap.
      { tag: 'link', attrs: { rel: 'preload', href: '/fonts/inter-latin-wght-normal.woff2', as: 'font', type: 'font/woff2', crossorigin: '' } },
      { tag: 'link', attrs: { rel: 'preload', href: '/fonts/ibm-plex-mono-latin-400-normal.woff2', as: 'font', type: 'font/woff2', crossorigin: '' } },
      { tag: 'link', attrs: { rel: 'preload', href: '/fonts/ibm-plex-mono-latin-500-normal.woff2', as: 'font', type: 'font/woff2', crossorigin: '' } },
      { tag: 'link', attrs: { rel: 'preload', href: '/fonts/space-grotesk-latin-wght-normal.woff2', as: 'font', type: 'font/woff2', crossorigin: '' } },
      { tag: 'link', attrs: { rel: 'icon', type: 'image/png', href: '/assets/icon-dark.png', media: '(prefers-color-scheme: dark)' } },
      { tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/assets/apple-touch-icon.png' } },
      { tag: 'meta', attrs: { property: 'og:image', content: 'https://fensu.io/assets/og-fensu-card.png' } },
      { tag: 'meta', attrs: { property: 'og:image:width', content: '1200' } },
      { tag: 'meta', attrs: { property: 'og:image:height', content: '630' } },
      { tag: 'meta', attrs: { name: 'twitter:card', content: 'summary_large_image' } },
      { tag: 'meta', attrs: { name: 'twitter:image', content: 'https://fensu.io/assets/og-fensu-card.png' } },
    ],
    social: [
      { icon: 'github', label: 'Fensu on GitHub', href: 'https://github.com/sqlstack-io/fensu' },
      { icon: 'discord', label: 'Fensu on Discord', href: 'https://discord.com/invite/gATNYuBK6' },
    ],
    components: {
      PageFrame: './src/components/PageFrame.astro',
      TwoColumnContent: './src/components/TwoColumnContent.astro',
      Header: './src/components/Header.astro',
      PageTitle: './src/components/PageTitle.astro',
      SiteTitle: './src/components/SiteTitle.astro',
      Pagination: './src/components/Pagination.astro',
      Footer: './src/components/Footer.astro',
      ThemeSelect: './src/components/ThemeSelect.astro',
    },
    customCss: ['./src/styles/fonts.css', './src/styles/fensu.css'],
    expressiveCode: {
      themes: [fensuDark, fensuLight],
      plugins: [pluginLineNumbers()],
      defaultProps: {
        showLineNumbers: true,
        // Command output has no line numbers.
        overridesByLang: {
          'bash,sh,shell,zsh,powershell': { frame: 'none' },
          'console,text,txt,plaintext,ansi': { frame: 'none', showLineNumbers: false },
        },
      },
      styleOverrides: {
        borderRadius: '0', borderWidth: '1px', borderColor: 'var(--sqb-line)',
        codeFontFamily: 'var(--sl-font-mono)', codeFontSize: '13px', codeLineHeight: '1.65',
        uiFontFamily: 'var(--sl-font)',
        frames: { shadowColor: 'transparent', frameBoxShadowCssValue: 'none' },
      },
    },
    sidebar,
    plugins: [starlightLlmsTxt({
      projectName: 'Fensu',
      description: 'Fensu enforces code boundaries and repository structure with executable rules.',
    })],
  }), fingerprintAssets()],
});
