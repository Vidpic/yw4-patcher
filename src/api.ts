// The commands of the program, see src-tauri/src/main.rs. A failed one throws the message for the player.
import { Channel, invoke } from '@tauri-apps/api/core';

/** The files the player chooses, by their paths. */
export type Kind = 'update' | 'keys' | 'patch';
export type Files = Record<Kind, string>;

export interface Defaults {
  patch: string | null;
  files: string[];
}

export interface PatchInfo {
  version: string;
  update_name: string;
}

/** Bytes written so far and in total. */
export interface Written {
  done: number;
  total: number;
}

/** With the speed in bytes per second, 0 while it is not known yet. */
export interface Progress extends Written {
  speed: number;
}

export const defaults = () => invoke<Defaults>('defaults');
export const patchInfo = (path: string) => invoke<PatchInfo>('patch_info', { path });
export const checkNsp = (update: string) => invoke<void>('check_nsp', { update });
export const checkKeys = (keys: string, update?: string) => invoke<void>('check_keys', { keys, update });
/** Returns a path for the finished file. */
export const checkUpdate = (files: Files) => invoke<string>('check_update', { ...files });
export const stopPatch = () => invoke<void>('stop');

export function applyPatch(files: Files, target: string, onprogress: (progress: Progress) => void) {
  const progress = new Channel<Written>();
  let first: { at: number; done: number } | undefined;
  progress.onmessage = ({ done, total }) => {
    const now = performance.now();
    first ??= { at: now, done };
    const seconds = (now - first.at) / 1000;
    onprogress({ done, total, speed: seconds < 2 ? 0 : (done - first.done) / seconds });
  };
  return invoke<void>('apply_patch', { ...files, target, progress });
}
