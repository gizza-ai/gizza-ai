// tool-batch.js — run a media tool over several files with the same settings,
// one at a time (ffmpeg keeps each whole file in memory), and offer the
// results separately or as one zip.

const size = (n) => (n < 1024 * 1024 ? `${Math.max(1, Math.round(n / 1024))} KB` : `${(n / 1024 / 1024).toFixed(1)} MB`);

/** "beach.png" processed to "output.jpg" → "beach.jpg": every result keeps
 * its own source's name. */
export function batchName(source, outName) {
  const ext = (/\.[a-z0-9]+$/i.exec(outName) || [''])[0];
  return source.replace(/\.[a-z0-9]{1,5}$/i, '') + ext;
}

/**
 * @param runOne (file) => Promise<{blob, outName}>
 * @param slug   names the zip
 */
export function createBatch({ slug, runOne }) {
  const root = document.createElement('section');
  root.className = 'tool-batch';
  root.setAttribute('aria-label', 'Several files');
  root.hidden = true;
  let files = [];
  let done = [];
  let urls = [];
  let turn = 0; // bumped to abandon a running batch

  const make = (tag, className, text) => {
    const n = document.createElement(tag);
    if (className) n.className = className;
    if (text) n.textContent = text;
    return n;
  };
  const go = make('button', 'tool-generate-btn');
  go.type = 'button';
  const status = make('p', 'tool-next-note');
  status.setAttribute('aria-live', 'polite');
  const list = make('ul', 'tool-batch-list');
  const zip = make('button', 'tool-widget-btn', 'Download all as a zip');
  zip.type = 'button';
  root.append(go, status, list, zip);

  const forget = () => {
    turn += 1;
    urls.forEach((u) => URL.revokeObjectURL(u));
    urls = [];
    done = [];
    zip.hidden = true;
  };
  const idle = () => {
    go.textContent = `Run on ${files.length} files`;
    go.classList.remove('is-running');
    go.dataset.running = '';
  };
  const drawList = () => {
    list.replaceChildren(...files.map((f) => {
      const li = make('li');
      li.append(make('span', 'tool-batch-name', f.name), make('span', 'tool-batch-state', size(f.size)));
      return li;
    }));
  };

  async function run() {
    forget();
    drawList();
    const mine = turn;
    go.textContent = 'Stop';
    go.classList.add('is-running');
    go.dataset.running = 'yes';
    let failed = 0;
    for (const [n, file] of files.entries()) {
      const state = list.children[n].querySelector('.tool-batch-state');
      status.textContent = `Working on ${n + 1} of ${files.length}…`;
      state.textContent = 'Working…';
      try {
        const r = await runOne(file);
        if (mine !== turn) return;
        const name = batchName(file.name, r.outName);
        const url = URL.createObjectURL(r.blob);
        urls.push(url);
        done.push({ name, blob: r.blob });
        const a = make('a', '', `Download (${size(r.blob.size)})`);
        a.href = url;
        a.download = name;
        a.setAttribute('aria-label', `Download ${name}`);
        state.replaceChildren(a);
      } catch (e) {
        if (mine !== turn) return;
        failed += 1;
        state.textContent = `Failed: ${(typeof e === 'string' ? e : e && e.message) || 'could not process this file'}`;
      }
    }
    idle();
    status.textContent = failed
      ? `Finished ${done.length} of ${files.length}. ${failed} failed.`
      : `All ${files.length} files are ready.`;
    zip.hidden = done.length < 2;
  }

  go.addEventListener('click', () => {
    if (!go.dataset.running) {
      run();
      return;
    }
    turn += 1; // the file being processed finishes, but nothing follows it
    for (const s of list.querySelectorAll('.tool-batch-state')) {
      if (s.textContent === 'Working…') s.textContent = 'Stopped';
    }
    status.textContent = `Stopped. ${done.length} of ${files.length} are ready.`;
    zip.hidden = done.length < 2;
    idle();
  });
  zip.addEventListener('click', async () => {
    zip.disabled = true;
    try {
      const { zipBlobs } = await import('./tool-zip.js');
      const url = URL.createObjectURL(await zipBlobs(done));
      const a = make('a');
      a.href = url;
      a.download = `${slug}.zip`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 60_000);
    } catch (e) {
      status.textContent = (e && e.message) || "Couldn't make the zip. Download the files one by one.";
    } finally {
      zip.disabled = false;
    }
  });

  return {
    root,
    /** Two or more files show the panel; fewer hide it. */
    setFiles(next) {
      forget();
      files = next;
      root.hidden = files.length < 2;
      if (root.hidden) return;
      drawList();
      idle();
      status.textContent = 'The settings above apply to every file.';
    },
    /** Results made with other settings are no longer what the page shows. */
    settingsChanged() {
      if (root.hidden || (!done.length && !go.dataset.running)) return;
      forget();
      drawList();
      idle();
      status.textContent = 'Settings changed. Run again to apply them.';
    },
  };
}
