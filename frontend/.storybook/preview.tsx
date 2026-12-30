import { definePreview } from '@storybook/react-vite'
import addonA11y from '@storybook/addon-a11y';
import addonDocs from '@storybook/addon-docs';

export default definePreview({
  addons: [addonA11y(), addonDocs()],
  initialGlobals: {
    viewport: { value: 'phone' },
  },
  parameters: {
    viewport: {
      options: {
        phone: { name: 'Phone · 390 × 844', styles: { width: '390px', height: '844px' } },
        tablet: { name: 'Tablet · 768 × 1024', styles: { width: '768px', height: '1024px' } },
        desktop: { name: 'Desktop · 1280 × 720', styles: { width: '1280px', height: '720px' } },
        wideDesktop: { name: 'Wide desktop · 1920 × 1080', styles: { width: '1920px', height: '1080px' } },
      },
    },
    controls: {
      matchers: {
       color: /(background|color)$/i,
       date: /Date$/i,
      },
    },
  },
});
