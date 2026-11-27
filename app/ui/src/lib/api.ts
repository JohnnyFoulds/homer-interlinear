import { invoke } from "@tauri-apps/api/core";
import type { PassageDto } from "./generated/PassageDto";
import type { TokenDetailDto } from "./generated/TokenDetailDto";
import type { ReverseDto } from "./generated/ReverseDto";

export const passage = (edition: string, book: number, from: number, to: number) =>
  invoke<PassageDto>("passage", { edition, book, from, to });
export const token = (id: string) => invoke<TokenDetailDto | null>("token", { id });
export const reverse = (book: number, from: number, to: number, method: string) =>
  invoke<ReverseDto>("reverse", { book, from, to, method });
export const lemma = (lemma: string) => invoke<string[]>("lemma", { lemma });
export const demoMode = () => invoke<boolean>("demo_mode");
export const benchMode = () => invoke<boolean>("bench_mode");
export const logTiming = (sample: Record<string, unknown>) =>
  invoke<void>("log_timing", { sample: { ...sample, at: new Date().toISOString() } });

/** Resolve after the DOM has been updated and painted. */
export const painted = () =>
  new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r())));
