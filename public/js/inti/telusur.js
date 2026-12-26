/* Mencari tombol di halaman, termasuk di dalam folder bertingkat dari 2.4.0. */

/** { wadah, slot, kunci } untuk tombol ber-id itu, atau null. */
export function telusur(wadah, id) {
  const keys = wadah.keys || [];
  for (let slot = 0; slot < keys.length; slot++) {
    const kunci = keys[slot];
    if (!kunci) continue;
    if (kunci.id === id) return { wadah, slot, kunci };
    const dalam = kunci.folder && telusur(kunci, id);
    if (dalam) return dalam;
  }
  return null;
}

/** Semua tombol di sebuah halaman atau folder, dari luar ke dalam. */
export const semuaTombol = (wadah) => (wadah.keys || []).flatMap((k) => (k ? [k, ...semuaTombol(k)] : []));
