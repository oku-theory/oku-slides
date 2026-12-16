import { afterEach, beforeEach, describe, expect, jest, test } from "bun:test";
import { createAutosave, wantsAutosave } from "./autosave";

/** A promise settled from outside, to hold a save open until the test says so. */
function gate() {
  let open!: () => void;
  const opened = new Promise<void>((r) => (open = r));
  return { opened, open };
}

describe("enregistrement automatique", () => {
  const deck = { dirty: true, path: "/d.oku-slides.pdf", editing: null };

  test("wantsAutosave deck modifié avec fichier : oui", () => {
    expect(wantsAutosave(deck, false)).toBe(true);
  });

  test("wantsAutosave deck sans modification : non", () => {
    expect(wantsAutosave({ ...deck, dirty: false }, false)).toBe(false);
  });

  test("wantsAutosave deck sans fichier : oui (il ira au dossier par défaut)", () => {
    expect(wantsAutosave({ ...deck, path: null }, false)).toBe(true);
  });

  test("wantsAutosave en pause (fichier remplacé, refusé) : non", () => {
    expect(wantsAutosave(deck, true)).toBe(false);
  });

  test("wantsAutosave historique ouvert : non (la version montrée ne s'écrit jamais ; le deck, à la fermeture)", () => {
    expect(wantsAutosave({ ...deck, history: { index: 0 } }, false)).toBe(false);
    expect(wantsAutosave({ ...deck, history: null }, false)).toBe(true);
  });

  test("wantsAutosave pack modifié : oui, intégré compris (une version par session d'édition)", () => {
    expect(wantsAutosave({ dirty: true, path: null, editing: { builtin: false, leased: true } }, false)).toBe(true);
    expect(wantsAutosave({ dirty: true, path: null, editing: { builtin: true, leased: true } }, false)).toBe(true);
  });

  test("wantsAutosave is false for a tab without its lease", () => {
    expect(wantsAutosave({ dirty: true, path: null, read_only: false, editing: { leased: false } }, false)).toBe(false);
  });

  test("wantsAutosave is true for a dirty leased theme tab", () => {
    expect(wantsAutosave({ dirty: true, path: null, editing: null, theming: { leased: true, read_only: false } }, false)).toBe(true);
  });

  test("wantsAutosave is false for a read-only theme tab", () => {
    expect(wantsAutosave({ dirty: true, path: null, editing: null, theming: { leased: false, read_only: true } }, false)).toBe(false);
  });

  test("wantsAutosave is true for a tab holding its lease", () => {
    expect(wantsAutosave({ dirty: true, path: null, read_only: false, editing: { leased: true } }, false)).toBe(true);
  });

  describe("createAutosave", () => {
    // Fake timers: the delays advance only when the test says so, whatever the CPU load.
    beforeEach(() => jest.useFakeTimers());
    afterEach(() => jest.useRealTimers());

    test("createAutosave plusieurs changements rapprochés : un seul enregistrement", async () => {
      let saves = 0;
      const a = createAutosave(async () => void saves++, 20);
      a.schedule();
      jest.advanceTimersByTime(5);
      a.schedule();
      jest.advanceTimersByTime(5);
      a.schedule();
      jest.advanceTimersByTime(19);
      expect(saves).toBe(0);
      jest.advanceTimersByTime(1);
      await a.flush();
      expect(saves).toBe(1);
    });

    test("createAutosave rien avant le délai", () => {
      let saves = 0;
      const a = createAutosave(async () => void saves++, 30);
      a.schedule();
      jest.advanceTimersByTime(29);
      expect(saves).toBe(0);
      a.cancel();
      jest.advanceTimersByTime(1);
      expect(saves).toBe(0);
    });

    test("createAutosave flush enregistre tout de suite ce qui attend", async () => {
      let saves = 0;
      const a = createAutosave(async () => void saves++, 1000);
      a.schedule();
      await a.flush();
      expect(saves).toBe(1);
    });

    test("createAutosave flush sans rien en attente n'enregistre pas", async () => {
      let saves = 0;
      const a = createAutosave(async () => void saves++, 1000);
      await a.flush();
      expect(saves).toBe(0);
    });

    test("createAutosave jamais deux enregistrements à la fois ; le changement pendant l'écriture suit", async () => {
      let running = 0;
      let most = 0;
      let saves = 0;
      const gates = [gate(), gate()];
      const a = createAutosave(async () => {
        running++;
        most = Math.max(most, running);
        await gates[saves].opened;
        saves++;
        running--;
      }, 5);
      a.schedule();
      jest.advanceTimersByTime(5);
      expect(running).toBe(1);
      a.schedule();
      jest.advanceTimersByTime(5);
      expect(running).toBe(1);
      for (const g of gates) g.open();
      await a.flush();
      expect(most).toBe(1);
      expect(saves).toBe(2);
    });

    test("createAutosave flush pendant une écriture attend aussi celle qui suit", async () => {
      let saves = 0;
      const gates = [gate(), gate()];
      const a = createAutosave(async () => {
        await gates[saves].opened;
        saves++;
      }, 1);
      a.schedule();
      jest.advanceTimersByTime(1);
      a.schedule();
      const flushed = a.flush();
      for (const g of gates) g.open();
      await flushed;
      expect(saves).toBe(2);
    });

    test("createAutosave une erreur n'arrête pas les suivants", async () => {
      let calls = 0;
      const a = createAutosave(async () => {
        calls++;
        if (calls === 1) throw new Error("disque");
      }, 5);
      a.schedule();
      jest.advanceTimersByTime(5);
      await a.flush();
      a.schedule();
      jest.advanceTimersByTime(5);
      await a.flush();
      expect(calls).toBe(2);
    });
  });
});
