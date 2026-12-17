import { mkdir, writeFile } from 'fs/promises';

import browserslist from 'browserslist';
import { browserslistToTargets, transform, type TransformResult } from 'lightningcss';
import { compile } from 'sass';

const CLR_RESET = '\x1b[0m';
const CLR_BC = '\x1b[1;35m';
const CLR_BG = '\x1b[1;32m';
const CLR_C = '\x1b[36m';

const OUT_DIR = 'dist/';

const SCSS_FILE_LIST = [
  'footnote',
  'footnote-legacy',
  'general',
  'media-slider',
  'search',
  'style',
  'theme-list',
  'youtube',
];

const THEME_DIR = 'catppuccin/';
const THEME_FILES = ['au-lait', 'frappe', 'latte', 'macchiato', 'mocha'];

// Keep browserslist readable.
// oxfmt-ignore
const TARGET_VERSION = [
  'last 2 chrome version',
  'last 2 firefox version',
  'last 2 safari version'
];

const encoder = new TextEncoder();
const decoder = new TextDecoder();

const compileScss = (input: string): Uint8Array<ArrayBuffer> => {
  const result = compile(input, { style: 'expanded' });

  return encoder.encode(result.css);
};

const optimize = (filename: string, code: Uint8Array): TransformResult =>
  transform({
    filename,
    code,
    minify: true,
    targets: browserslistToTargets(browserslist(TARGET_VERSION)),
  });

const build = async (input: string, output: string): Promise<void> => {
  const css = compileScss(input);
  const optimized = optimize(input, css);

  await writeFile(`${OUT_DIR}${output}`, decoder.decode(optimized.code));

  const fileName = output.padEnd(32, ' ');
  console.info(`[INFO]: ${CLR_BC}sass ${CLR_C}${fileName}${CLR_RESET} 🎁 ${optimized.code.length} bytes`);
};

await (async (): Promise<void> => {
  const start = performance.now();

  await Promise.all([mkdir(OUT_DIR, { recursive: true }), mkdir(`${OUT_DIR}${THEME_DIR}`, { recursive: true })]);

  const list = [
    { dir: '', files: SCSS_FILE_LIST },
    { dir: THEME_DIR, files: THEME_FILES },
  ];

  await Promise.all(list.flatMap(x => x.files.map(file => build(`${x.dir}${file}.scss`, `${x.dir}${file}.css`))));

  const time = Math.floor(performance.now() - start);
  console.info(`${CLR_BG}✔ ${CLR_BC}sass${CLR_RESET} Finished in ${CLR_BG}${time} ms${CLR_RESET}\n`);
})();
