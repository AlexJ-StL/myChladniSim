export function accessTrackStore(mode, operation) {
  return new Promise((resolve, reject) => {
    const open = indexedDB.open('chladni-lab', 1);
    open.onupgradeneeded = () => open.result.createObjectStore('tracks');
    open.onerror = () => reject(open.error);
    open.onsuccess = () => {
      const db = open.result;
      try {
        const tx = db.transaction('tracks', mode);
        const request = operation(tx.objectStore('tracks'));
        tx.oncomplete = () => resolve(request.result);
        tx.onabort = () => reject(tx.error);
      } catch (error) {
        reject(error);
      } finally {
        db.close();
      }
    };
  });
}

// Probe first so an unsupported replacement leaves the working player intact.
export function canPlayTrack(url, signal) {
  return new Promise(resolve => {
    const probe = new Audio();
    const timeout = setTimeout(() => finish(false), 10000);
    const cancel = () => finish(false);
    function finish(valid) {
      signal.removeEventListener('abort', cancel);
      clearTimeout(timeout);
      probe.onloadedmetadata = probe.onerror = null;
      probe.removeAttribute('src');
      probe.load();
      resolve(valid);
    }
    signal.addEventListener('abort', cancel);
    probe.preload = 'metadata';
    probe.onloadedmetadata = () => finish(probe.duration > 0);
    probe.onerror = () => finish(false);
    probe.src = url;
  });
}
