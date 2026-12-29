import adapter from "@sveltejs/adapter-static";

/** @type {import('@sveltejs/kit').Config} */
const config = {
  kit: {
    adapter: adapter({
      pages: "dist",
      assets: "dist",
      fallback: "index.html",
      precompress: false,
      strict: true,
    }),
    prerender: {
      handleUnseenRoutes: "ignore",
    },
    paths: {
      relative: false,
    },
    alias: {
      // For the generated C header shown on the OTHER LANGUAGES page.
      "$sdk-c": "../auto-drive-sdk-c",
    },
  },
};

export default config;