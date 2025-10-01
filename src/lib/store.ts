import { writable, type Writable } from 'svelte/store';

// If you're NOT on SvelteKit, replace `browser` with: const browser = typeof window !== 'undefined';
import { browser } from '$app/environment';

export type BoolStore = Writable<boolean> & {
  toggle: () => void;
};

export function booleanStore(key: string, initial = false): BoolStore {
  const start = () => {
    if (!browser) return initial;
    const saved = localStorage.getItem(key);
    return saved === null ? initial : saved === 'true';
  };

  const store = writable<boolean>(start());

  // write-through + cross-tab sync
  if (browser) {
    store.subscribe((v) => localStorage.setItem(key, String(v)));
    const onStorage = (e: StorageEvent) => {
      if (e.key === key && e.newValue !== null) {
        store.set(e.newValue === 'true');
      }
    };
    window.addEventListener('storage', onStorage);
  }

  return {
    subscribe: store.subscribe,
    set: store.set,
    update: store.update,
    toggle: () => store.update((v) => !v)
  };
}

// Example singletons you can import directly:
export const isDraggingModuleOne = booleanStore('isDraggingModuleOne', false);
export const darkMode = booleanStore('darkMode', false);
