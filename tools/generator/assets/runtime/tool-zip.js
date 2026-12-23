// tool-zip.js — build a .zip of finished files on the device. Files are stored,
// not compressed: images, video and audio are compressed already.

const TABLE = Uint32Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});

export function crc32(bytes) {
  let c = 0xffffffff;
  for (let i = 0; i < bytes.length; i++) c = TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

/** "a.png", "a.png" → "a.png", "a (2).png" (case-insensitively, for Windows). */
export function uniqueNames(names) {
  const used = new Set();
  return names.map((raw) => {
    const name = String(raw).replace(/[\\/:*?"<>|\u0000-\u001f]/g, '_').replace(/^\.+/, '') || 'file';
    const dot = name.lastIndexOf('.');
    const [stem, ext] = dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, ''];
    let out = name;
    for (let n = 2; used.has(out.toLowerCase()); n++) out = `${stem} (${n})${ext}`;
    used.add(out.toLowerCase());
    return out;
  });
}

const MAX = 0xffffffff; // ZIP64 is not written

/** entries: [{name, blob}] → a zip Blob. */
export async function zipBlobs(entries, date = new Date()) {
  const names = uniqueNames(entries.map((e) => e.name));
  const time = (date.getHours() << 11) | (date.getMinutes() << 5) | (date.getSeconds() >> 1);
  const day = (Math.max(0, date.getFullYear() - 1980) << 9) | ((date.getMonth() + 1) << 5) | date.getDate();
  const parts = [];
  const central = [];
  let offset = 0;
  if (entries.length > 0xffff) throw new Error('Too many files for one zip.');
  for (const [n, { blob }] of entries.entries()) {
    const name = new TextEncoder().encode(names[n]);
    const crc = crc32(new Uint8Array(await blob.arrayBuffer()));
    if (offset + blob.size > MAX) throw new Error('These files are too big for one zip. Download them one by one.');
    const head = (sig, isCentral) => {
      const v = new DataView(new ArrayBuffer(isCentral ? 46 : 30));
      let p = 0;
      const u16 = (x) => { v.setUint16(p, x, true); p += 2; };
      const u32 = (x) => { v.setUint32(p, x, true); p += 4; };
      u32(sig);
      if (isCentral) u16(20);
      u16(20); u16(0x0800); u16(0); // version, UTF-8 names, stored
      u16(time); u16(day);
      u32(crc); u32(blob.size); u32(blob.size);
      u16(name.length); u16(0);
      if (isCentral) { u16(0); u16(0); u16(0); u32(0); u32(offset); }
      return v.buffer;
    };
    parts.push(head(0x04034b50, false), name, blob);
    central.push(head(0x02014b50, true), name);
    offset += 30 + name.length + blob.size;
  }
  const size = central.reduce((s, c) => s + c.byteLength, 0);
  const end = new DataView(new ArrayBuffer(22));
  end.setUint32(0, 0x06054b50, true);
  end.setUint16(8, entries.length, true);
  end.setUint16(10, entries.length, true);
  end.setUint32(12, size, true);
  end.setUint32(16, offset, true);
  return new Blob([...parts, ...central, end.buffer], { type: 'application/zip' });
}
