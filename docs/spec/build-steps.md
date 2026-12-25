# Build steps in skillwright.md

Status: proposal for [#151](https://github.com/osdlc/skillwright/issues/151).
Not built, not part of [structure v2](structure-v2.md), and not accepted. The
[open questions](#open-questions) are the owner's.

A **build step** is a command that makes a file the vault ships, such as
bundling `src/cli.ts` into `scripts/tool.js`. Today the author runs it before
`skillwright build`. This proposal lets `skillwright.md` declare it, so that
`build` can run it.

## Is it ready to build?

No. The [roadmap](roadmap.md) (M2, Q9) takes this only if dev's move to v2
shows that a task runner is not enough. As of 2026-12-25 there is no such
evidence:

- dev's vaults have not moved: `solutions/ontological/plugin/skillwright.md`
  still has the v1 `build.assets` and `build.out`.
- [osdlc/skills](https://github.com/osdlc/skills) is on v2 and does have a
  step. It bundles two scripts with `bun run bundle`, then runs
  `skillwright build --yes`. Two lines in its CI do the job.
- The cost of waiting is low. A build whose hook names a script that was never
  made already stops with `plugin-root-not-shipped` and writes nothing.

Build it when a vault has a step that its own task runner cannot run in the
right place, or when people keep forgetting to run one.

## The risk

Today `skillwright build` only reads a vault and writes `dist/`. With steps,
building a vault runs commands that the vault's author chose, with the user's
own files, network and credentials. Someone who clones a vault to look at it,
or an agent told to "build this", would run a stranger's code.

A command in `skillwright.md` cannot be made safe by inspecting it:
`bun run bundle` looks harmless and runs whatever `package.json` says. So the
protection is consent, given by the person and kept outside the vault.

## Proposal

### The key

```yaml
build:
  before:
    - [bun, install, --frozen-lockfile]
    - [bun, run, bundle]
```

1. `build.before` is a list of steps. A step is a list of strings: the program,
   then its arguments. It is started directly, with no shell, so quoting,
   `&&`, `$VAR` and globs mean nothing and a step reads the same on every
   platform. An author who wants a shell names it: `[sh, -c, "a && b"]`.
2. A step written as one string is refused, with the list form in the message.
   An empty list, or an empty program, is refused too.
3. Steps are declared in the root file only. A marketplace or plugin note
   cannot declare one, so there is one place to look.

### Which commands run steps

| Command | Runs steps? | Why |
|---|---|---|
| `build` | Yes, with consent | It is the verb that writes. |
| `build --dry-run` | No. It lists them, and says the result is for the files as they are now. | It writes nothing. |
| `check` | Never, trusted or not | It must not write to the source tree, and it runs in CI on other people's pull requests. |
| `bump` | Never | `--changed-since <ref>` builds an old commit in a temporary folder, and consent for today's vault does not cover it. See rule 18. |
| `init` | Never | It reads no root file. |
| tradecraft-core, tradecraft-wasm | Never | The core parses the steps and returns them. Only the CLI starts a program, so an app that embeds the core cannot run one by accident. |

### Consent

4. Steps run only when one of these holds:
   - the vault is trusted on this machine, granted with `skillwright trust`,
     and its steps are the ones that were trusted. The grant is for the vault
     root plus a digest of the parsed steps (each program and its arguments, in
     order), so a step that is added or edited asks again, and so does another
     vault at the same path with other steps;
   - this run has `--trust`, which covers one run and is never saved;
   - on a terminal, the user answers yes to a prompt that lists the steps. The
     default is no, and a yes covers one run.
5. **`--yes` is not consent.** It accepts writes to `dist/`, and guides, CI
   and the skillwright skills already pass it by habit. If it covered steps,
   every existing `build --yes` would start running commands the day a vault
   added them.
6. Without consent, `build` stops before it writes anything and exits 2. It
   does not skip the steps and carry on, because that would ship stale files
   with no sign. `--no-steps` builds the files as they are, on purpose.
7. A vault cannot grant itself trust: no key in the vault can grant consent,
   and the grant lives in the user's state folder.
8. The steps are printed before they run, trusted or not, one per line, with
   control characters escaped so that a step cannot hide part of itself from
   the terminal.
9. The plugin's own skills tell an agent to stop and ask the person when a
   build reports untrusted steps, and never to add `--trust` by itself. They
   and `docs/guide/getting-started.md` also say to build someone else's branch
   with `--no-steps`.

What consent does not cover: a trusted step still runs with all of the user's
rights. There is no sandbox. The digest covers a step's program and arguments,
not what it runs: after `gh pr checkout`, a trusted `bun run bundle` runs the
`package.json` of that pull request. That is what `--no-steps` is for (rule 9).

### Running them

10. Order: read the root file, get consent, run the steps, then load the vault,
    plan, ask about `dist/` and write. The steps come before the load because
    the files they make are part of what it checks. Today `resolve_run` reads
    the root file and loads the vault in one call, so this splits it.
11. Steps run one at a time, in order, from the vault root. The environment is
    the caller's, unchanged.
12. A bare program name is looked up on the absolute entries of `PATH`. A
    program written with a `/` is resolved against the vault root.
13. A step's output goes to stderr. Stdout stays the report, so `--json` is
    still one document.
14. A step that cannot start, exits non-zero or is killed stops the build: no
    later step runs, `dist/` is untouched, and the exit code is 2. The message
    names the step and its exit code. Files that earlier steps wrote stay.
15. `--marketplace` and `--harness` do not filter steps.
16. There is no time limit. Ctrl-C stops the step and the build.

### `check` and stale outputs

17. `check` does not warn that a step's output looks older than its source. To
    know, it would need each step's inputs and outputs declared, and file times
    mean nothing after a `git clone`, which gives every file the time of the
    checkout. The task runner that CI uses can say this properly.

### `bump --changed-since`

18. A ref whose root file declares steps is refused as a baseline, with exit 2.
    Its build holds only what is committed, and a step's output usually is
    not, so the build would fail or count every such file as a change. The
    message names the steps and the way that works today: build the old version
    yourself and pass its folder, `--changed-since <dir>`.

### Older versions

skillwright 0.12 warns that `build.before` is not a key it reads, ignores it,
and builds. So an older CLI builds such a vault without its steps. The warning
is the only sign.

## Prior art

- [`trust-repo`](https://github.com/osdlc/osdlc/tree/main/packages/rust/trust-repo),
  our own crate, is this consent model: a grant per folder kept outside every
  checkout, plus a flag for one run. `customs` in dev uses it, with the same
  two spellings, `customs trust` and `--trust`. It keys a grant on the folder
  alone. The digest needs an addition there first; its TypeScript twin already
  has grants for a named scope, which the Rust crate has not ported.
- [`command-seam`](https://github.com/osdlc/osdlc/tree/main/packages/rust/command-seam),
  our own crate, starts programs without a shell, looks a name up on the
  absolute `PATH` entries (`which_absolute`), and has a fake for tests.
- direnv and mise ask before they use a folder's file. direnv asks again when
  the file changes. npm runs a package's install scripts unless told not to;
  pnpm 10 stopped doing that by default.

## Open questions

- **Q1. Build it now, or wait?** Recommendation: wait for the need described
  above. Moving dev's vaults to v2 is what will show it.
- **Q2. Does trust end when the steps change?** Recommendation: yes, by the
  digest in rule 4. Without it, a maintainer who trusted their vault once and
  then checks out an outside pull request runs any step it adds, unasked. The
  digest stops that, the cheapest attack. It does not stop a pull request that
  changes the script a trusted step calls; `--no-steps` covers that (rule 9).
  The other choice is `customs`' rule, where a grant lasts until it is
  withdrawn: simpler, but it leaves both cases open.
- **Q3. What does a grant cover: the vault root or the whole repository?**
  Recommendation: the vault root. That is the folder whose steps run, and a
  repository can hold several vaults. The cost is one grant per worktree.
- **Q4. List form only, or strings through a shell as well?** The issue's
  example is a string. Recommendation: list form only. A string needs a shell,
  and which one differs by platform.
- **Q5. May CI pass `--trust`?** Recommendation: yes, in a workflow that
  already runs the repository's code. Not in one that builds an outside pull
  request with secrets available.

## Acceptance criteria, when it is built

- [ ] A test plants a step that writes a marker file, and shows it never runs
      under `check`, `bump --changed-since`, `build --dry-run`, or `build --yes`
      with no grant.
- [ ] `build --yes` with untrusted steps exits 2, writes nothing, and names
      `skillwright trust` and `--trust`.
- [ ] A step added or edited after the grant does not run without new consent.
- [ ] Reformatting `build.before` without changing a step keeps the grant.
- [ ] `bump --changed-since <ref>` over a ref that declares steps exits 2 and
      names `--changed-since <dir>`.
- [ ] `--trust` runs the steps once and saves nothing.
- [ ] A file a step makes is in the same build's pack.
- [ ] A failing second step stops the third, leaves `dist/` byte for byte as it
      was, and exits 2.
- [ ] With `--json`, a step that prints to stdout does not change the document.
- [ ] A step holding an escape sequence is printed escaped.
- [ ] tradecraft-core and tradecraft-wasm do not depend on `command-seam`.
- [ ] structure-v2.md, `docs/reference/skillwright-md.md`, the README and the
      plugin's `setup` and `author` skills describe it. The skills and
      `docs/guide/getting-started.md` say to build someone else's branch with
      `--no-steps`.
