import resolve from '@rollup/plugin-node-resolve';
import terser from '@rollup/plugin-terser';
import postcss from 'rollup-plugin-postcss';
import copy from 'rollup-plugin-copy';
import serve from 'rollup-plugin-serve';

const isProduction = process.env.BUILD === 'production';

export default {
  input: 'src/index.js',
  treeshake: isProduction,
  output: {
    file: 'dist/cyth.js',
    format: 'esm',
  },
  plugins: [
    !isProduction && serve({
      contentBase: 'dist',
      port: 8080,
    }),

    isProduction && terser({
      mangle: {
        reserved: ['Module'],
      },
    }),

    {
      name: 'disable-node-builtins',
      resolveId(id) {
        if (['fs', 'path', 'crypto', 'os', 'stream', 'util', 'buffer'].includes(id)) return '\0' + id;
      },
      load(id) {
        if (id.startsWith('\0')) return 'export default {}';
      },
    },
    
    {
      name: 'monaco-marked-esm',
      transform(code, id) {
        if (id.endsWith('vs/base/common/marked/marked.js')) {
          return `const __m = {};\n(function(module, exports) {\n${code}\n})(__m, __m);\nexport const Renderer = __m.exports.Renderer;\nexport const parse = __m.exports.parse;\nexport default __m.exports;`;
        }
      },
    },

    resolve({ browser: true, }),
    postcss({ inject: true, minimize: true }),
    copy({
      targets: [
        { src: 'public/index.html', dest: 'dist' },
        { src: 'public/codicon.ttf', dest: 'dist' },
        { src: 'public/favicon.ico', dest: 'dist' },
        { src: 'public/cyth.wasm', dest: 'dist' },
      ],
    }),
  ],
};