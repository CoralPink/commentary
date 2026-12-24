import { defineConfig, type LogLevel, type LogOrStringHandler, type RolldownOptions, type RollupLog } from 'rolldown';

declare const process: { env: { UUID_FALLBACK?: string } };

const ENTRIES = [
  { name: 'initialize', input: './initialize.ts' },
  { name: 'navigation', input: './navigation.ts' },
  { name: 'serviceworker', input: './serviceworker.ts' },
  { name: 'search-worker', input: './search/worker/entry.ts' },

  { name: 'codeblock', input: './extensions/codeblock.ts' },
  { name: 'footnote', input: './extensions/footnote.ts' },
  { name: 'footnote-legacy', input: './extensions/footnote-legacy.ts' },
  { name: 'media-slider', input: './extensions/media-slider.ts' },
  { name: 'video', input: './extensions/video.ts' },
  { name: 'youtube', input: './extensions/youtube.ts' },
];

const OUT_DIR = './dist';

const fatalLevels = new Set(['warn', 'error']);

const makeConfig = ({ name, input }: (typeof ENTRIES)[number]): RolldownOptions => ({
  input,
  transform: {
    define: {
      ENABLE_UUID_FALLBACK: String(process.env.UUID_FALLBACK === '1'),
    },
  },
  output: {
    dir: OUT_DIR,
    entryFileNames: `${name}.js`,
    minify: true,
    comments: {
      annotation: false,
    },
  },
  onLog: (level: LogLevel, log: RollupLog, _defaultHandler: LogOrStringHandler): void => {
    console.log(log.message);

    // If you don't set it, the build seems to proceed without interruption even if warnings exist,
    // but I don't know the correct way to stop it...
    if (fatalLevels.has(level)) {
      throw new Error(log.message);
    }
  },
});

export default defineConfig(ENTRIES.map(makeConfig));
