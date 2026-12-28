/** What this browser remembers. If it cannot, nothing depends on it. */
export const store = {
  get(name: string): string | null {
    try {
      return localStorage.getItem(`crawlroad-${name}`);
    } catch {
      return null;
    }
  },
  set(name: string, value: string): void {
    try {
      localStorage.setItem(`crawlroad-${name}`, value);
    } catch {
      // Not kept.
    }
  },
  remove(name: string): void {
    try {
      localStorage.removeItem(`crawlroad-${name}`);
    } catch {
      // It was not there.
    }
  },
};
