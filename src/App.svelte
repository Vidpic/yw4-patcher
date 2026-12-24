<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { open, save } from '@tauri-apps/plugin-dialog';
  import { revealItemInDir } from '@tauri-apps/plugin-opener';
  import * as api from './api';
  import type { Files, Kind, PatchInfo } from './api';
  import type { State, Step } from './steps';
  import Progress from './Progress.svelte';
  import Steps from './Steps.svelte';

  const STEPS = ['Update', 'prod.keys', 'Patch', 'Speichern', 'Patchen'];

  let at = $state(1); // the step shown; 5 is the work itself
  let files: Files = $state({ update: '', keys: '', patch: '' });
  let errors: Files = $state.raw({ update: '', keys: '', patch: '' });
  let info = $state.raw<PatchInfo | null>(null);
  let checking = $state(false);
  let checked = $state(false); // all three files fit together
  let target = $state('');

  let step = $state<'choose' | 'work' | 'done' | 'failed'>('choose');
  let progress = $state.raw<api.Progress | null>(null); // null while the patch itself is being read
  let failure = $state('');
  let dragging = $state(false);

  interface Page {
    title: string;
    text: string;
    filter?: [name: string, extensions: string[]];
  }
  const KINDS: Kind[] = ['update', 'keys', 'patch'];
  const pages: Page[] = $derived([
    { title: 'Update-Datei', text: `Wähle die ${info?.update_name ?? '2.2.0'} Update-NSP aus oder ziehe sie rein.`, filter: ['Update', ['nsp']] },
    { title: 'prod.keys', text: 'Wähle die prod.keys deiner Konsole aus oder ziehe sie rein.', filter: ['prod.keys', ['keys', 'txt', 'dat']] },
    { title: 'Patch-Datei', text: 'Wähle die .yw4patch-Datei der Übersetzung aus oder ziehe sie rein.', filter: ['Patch', ['yw4patch']] },
    { title: 'Speichern', text: 'Wähle den Speicherort aus.' },
  ]);
  const page = $derived(pages[at - 1]);
  const kind: Kind | undefined = $derived(KINDS[at - 1]);
  const dropping = $derived(dragging && !!kind);
  const file = $derived(kind ? files[kind] : target);

  // the first step that still needs something; 4 once all files fit together
  const next = $derived.by(() => {
    const n = KINDS.findIndex((k) => !files[k] || errors[k] || (k === 'patch' && !checked));
    return n < 0 ? 4 : n + 1;
  });
  const wrong = $derived(errors[KINDS[next - 1]] ? next : 0);
  const steps: Step[] = $derived(
    STEPS.map((name, i) => {
      const n = i + 1;
      let state: State = 'waiting';
      if (step === 'done' || (step === 'choose' ? n < next : n < 5)) state = 'done';
      if (step === 'choose' ? n === wrong : step === 'failed' && n === 5) state = 'wrong';
      else if (n === at && step !== 'done') state = 'current';
      const open = step !== 'work' && n !== at && n <= next;
      if (open && state === 'waiting') state = 'ready';
      return { name, state, open, reached: step !== 'choose' || n <= next };
    }),
  );

  let run = 0;
  /** Checks as much as the files chosen so far allow: first each file alone, then together.
   *  False if a newer check took over. */
  async function check() {
    const mine = ++run;
    const { update, keys, patch } = files;
    const found: Files = { update: '', keys: '', patch: '' };
    const attempt = async <T,>(about: (text: string) => Kind, command: () => Promise<T>) => {
      try {
        return await command();
      } catch (e) {
        found[about(String(e))] = String(e);
      }
    };
    // reading the update can fail because of the keys, too; the messages about them name the file
    const either = (text: string): Kind => (text.includes('prod.keys') ? 'keys' : 'update');

    checking = true;
    const [name] = await Promise.all([
      patch && attempt(() => 'patch', () => api.patchInfo(patch)),
      update && attempt(() => 'update', () => api.checkNsp(update)),
      keys && attempt(() => 'keys', () => api.checkKeys(keys)),
    ]);
    let out: string | undefined;
    if (update && keys && !found.update && !found.keys) {
      if (name) out = await attempt(either, () => api.checkUpdate({ update, patch, keys }));
      else await attempt(either, () => api.checkKeys(keys, update));
    }
    if (mine !== run) return false;
    info = name || null;
    errors = found;
    checked = !!out;
    if (out) target = out;
    checking = false;
    return true;
  }

  const ENDINGS: Record<string, Kind> = { nsp: 'update', keys: 'keys', yw4patch: 'patch' };
  function slot(path: string) {
    return ENDINGS[path.toLowerCase().split('.').pop() ?? ''] ?? kind;
  }

  async function take(paths: string[]) {
    for (const p of paths) {
      const s = slot(p);
      if (s) files[s] = p;
    }
    if (await check()) at = next;
  }

  async function pick() {
    if (!kind) {
      const path = await save({ defaultPath: target, filters: [{ name: 'NSP-Datei', extensions: ['nsp'] }] });
      if (path) target = path;
      return;
    }
    const [name, extensions] = page.filter!;
    const path = await open({ multiple: false, filters: [{ name, extensions }] });
    if (!path) return;
    files[kind] = path;
    if (await check()) at = next;
  }

  let job = 0;
  async function start() {
    const mine = ++job;
    step = 'work';
    at = 5;
    progress = null;
    let result: 'done' | 'failed' = 'done';
    try {
      await api.applyPatch(files, target, (p) => {
        if (mine === job) progress = p;
      });
    } catch (e) {
      failure = String(e);
      result = 'failed';
    }
    if (mine === job) step = result;
  }

  /** Returns at once; the program removes the unfinished file in the background. */
  function stop() {
    job++;
    api.stopPatch();
    step = 'choose';
    at = 4;
  }

  async function go(n: number) {
    at = n;
    if (step === 'choose') return;
    // the finished file exists by now, so another name has to be suggested
    step = 'choose';
    await check();
  }

  onMount(() => {
    api.defaults().then((d) => take([...(d.patch ? [d.patch] : []), ...d.files]));
    const off = getCurrentWebview().onDragDropEvent(({ payload }) => {
      dragging = step === 'choose' && (payload.type === 'enter' || payload.type === 'over');
      if (payload.type === 'drop' && step === 'choose') take(payload.paths);
    });
    return () => off.then((f) => f());
  });
</script>

<div class="bg-base-100 flex h-full flex-col">
  <header class="bg-neutral mb-6 shrink-0 px-8 py-4 text-white">
    <h1 class="text-2xl leading-tight">Yo-kai Watch 4 Patcher</h1>
    <p class="text-sm">Patcht dein Yo-kai Watch 4 Update in wenigen Schritten.</p>
  </header>

  <nav class="px-8" aria-label="Schritte">
    <Steps {steps} onpick={go} />
  </nav>

  <main class="flex flex-1 flex-col overflow-x-hidden overflow-y-auto px-8 py-3">
    {#if step === 'choose'}
      <div class="my-auto pb-6">
        <h2 class="text-3xl">{page.title}</h2>
        <p class="mt-1 mb-6">{page.text}</p>
        <div class={['file', kind && 'drop', dropping ? 'dropping' : wrong === at && 'wrong']}>
          {#if dropping}
            <div class="text-lg">Hier loslassen</div>
          {:else}
            <div class="max-w-full truncate text-lg" title={file}>{file ? file.split(/[\\/]/).pop() : 'Noch keine Datei ausgewählt'}</div>
            <button class={['btn btn-sm shrink-0', !file && 'btn-go']} onclick={pick} disabled={at === 4 && !checked}>{file ? 'Ändern' : 'Auswählen'}</button>
          {/if}
        </div>
        <p class="text-error mt-3 min-h-5 text-sm" aria-live="polite">{kind && wrong === at ? errors[kind] : ''}</p>
      </div>
    {:else if step === 'work'}
      <Progress {progress} />
    {:else if step === 'done'}
      <div class="my-auto">
        <h2 class="text-3xl">Fertig und geprüft!</h2>
        <p class="mt-2">Installiere diese Datei statt des originalen Updates:</p>
        <p class="border-base-300 mt-3 rounded-2xl border-2 bg-white px-4 py-3 text-sm break-all select-text">{target}</p>
      </div>
    {:else}
      <div class="my-auto" role="alert">
        <h2 class="text-error text-3xl">Das hat nicht geklappt</h2>
        <p class="mt-2 select-text">{failure}</p>
      </div>
    {/if}
  </main>

  <footer class="flex min-h-[80px] items-start justify-end px-8 pt-3">
    {#if step === 'choose' && at === 4}
      <button class="btn btn-go" disabled={!checked || checking} onclick={start}>Patchen</button>
    {:else if step === 'work'}
      <button class="btn" disabled={!!progress && progress.done === progress.total} onclick={stop}>Abbrechen</button>
    {:else if step === 'done'}
      <button class="btn btn-go" onclick={() => revealItemInDir(target)}>Im Ordner zeigen</button>
    {/if}
  </footer>
</div>
