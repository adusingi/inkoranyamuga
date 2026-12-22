// The scripts that CI runs work the same on macOS and on Linux: no form
// whose meaning depends on the system or on the Node version.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";

const root = new URL("../..", import.meta.url).pathname;

/** Every shell script under scripts/, with its path from the crate. */
function shellScripts(dir = "scripts") {
  return readdirSync(join(root, dir)).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(join(root, path)).isDirectory()) return shellScripts(path);
    return path.endsWith(".sh") ? [path] : [];
  });
}

test("node --test names files, not a directory (Node 22 takes a directory as a module)", () => {
  const { scripts } = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  for (const [name, command] of Object.entries(scripts)) {
    for (const [, args] of command.matchAll(/node --test ([^&|;]*)/g)) {
      for (const arg of args.trim().split(/\s+/)) {
        assert.match(arg, /\.test\.mjs$/, `${name}: "${arg}" is not a test file pattern`);
      }
    }
  }
});

// Each form means another thing (or fails) on one of the two systems.
const FORMS = [
  [/\bstat\s+-[fc]\b/, "stat -f is BSD, stat -c is GNU"],
  [/\bsed\s+-i\b/, "sed -i takes a suffix argument on BSD only"],
  [/\bgrep\s+-[a-zA-Z]*P/, "grep -P is GNU only"],
  [/\bdate\s+-[dvj]\b/, "date -d is GNU, date -v and -j are BSD"],
  [/\bbase64\s+-[dD]\b/, "base64 -D is BSD, -d is GNU"],
  [/\bshasum\b|\bsha256sum\b|\bmd5\b/, "shasum is not on every Linux, sha256sum not on macOS"],
  [/^#!\/bin\/zsh/m, "zsh is not on the Linux runner"],
];

test("the shell scripts use no form that differs between macOS and Linux", () => {
  const found = [];
  for (const path of shellScripts()) {
    const text = readFileSync(join(root, path), "utf8");
    for (const [form, why] of FORMS) if (form.test(text)) found.push(`${path}: ${why}`);
  }
  assert.deepEqual(found, []);
});
