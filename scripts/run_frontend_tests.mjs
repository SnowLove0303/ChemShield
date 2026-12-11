import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const esbuild = require(
  path.resolve("node_modules/.pnpm/esbuild@0.25.12/node_modules/esbuild"),
);

const outFile = path.resolve("tests/.tmp_export_sds.cjs");
await esbuild.build({
  entryPoints: [path.resolve("tests/export_and_sds.test.ts")],
  bundle: true,
  platform: "node",
  format: "cjs",
  outfile: outFile,
  plugins: [
    {
      name: "url-stub",
      setup(build) {
        build.onResolve({ filter: /\?url$/ }, (args) => ({
          path: args.path,
          namespace: "url-stub",
        }));
        build.onLoad({ filter: /.*/, namespace: "url-stub" }, () => ({
          contents: 'export default "";',
          loader: "js",
        }));
      },
    },
  ],
});

try {
  const res = spawnSync(process.execPath, ["--test", outFile], {
    stdio: "inherit",
  });
  process.exitCode = res.status ?? 1;
} finally {
  if (fs.existsSync(outFile)) {
    fs.unlinkSync(outFile);
  }
}
