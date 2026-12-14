import type { TokenRegistry } from '../engine/meinter-types.js';

export type MeInterFileHandle =
  | { kind: 'tauri'; path: string }
  | { kind: 'web'; handle: FileSystemFileHandle };

export interface OpenedMeInterFile {
  content: string;
  name: string;
  handle?: MeInterFileHandle;
}

export interface SavedMeInterFile {
  name: string;
  handle?: MeInterFileHandle;
}

interface FilePickerAcceptType {
  description?: string;
  accept: Record<string, string[]>;
}

interface WindowWithFilePicker extends Window {
  showOpenFilePicker?: (options?: {
    multiple?: boolean;
    types?: FilePickerAcceptType[];
  }) => Promise<FileSystemFileHandle[]>;
  showSaveFilePicker?: (options?: {
    suggestedName?: string;
    types?: FilePickerAcceptType[];
  }) => Promise<FileSystemFileHandle>;
}

export function isTauriRuntime(): boolean {
  if (typeof window === 'undefined') return false;
  return '__TAURI_INTERNALS__' in window || '__TAURI__' in window;
}

function basename(filePath: string): string {
  const parts = filePath.split(/[\\/]/);
  return parts[parts.length - 1] || 'untitled.meinter';
}

function isAbortError(error: unknown): boolean {
  return error instanceof DOMException && error.name === 'AbortError';
}

export async function openMeInterFile(): Promise<OpenedMeInterFile | null> {
  if (isTauriRuntime()) {
    const [{ open }, { readTextFile }] = await Promise.all([
      import('@tauri-apps/plugin-dialog'),
      import('@tauri-apps/plugin-fs'),
    ]);
    const selected = await open({
      multiple: false,
      filters: [{ name: 'meInter Document', extensions: ['meinter', 'json'] }],
    });
    if (!selected || typeof selected !== 'string') return null;
    const content = await readTextFile(selected);
    return {
      content,
      name: basename(selected),
      handle: { kind: 'tauri', path: selected },
    };
  }

  const pickerWin = window as WindowWithFilePicker;
  if (pickerWin.showOpenFilePicker) {
    try {
      const [handle] = await pickerWin.showOpenFilePicker({
        multiple: false,
        types: [
          {
            description: 'meInter Document',
            accept: { 'application/json': ['.meinter', '.json'] },
          },
        ],
      });
      if (!handle) return null;
      const file = await handle.getFile();
      return {
        content: await file.text(),
        name: file.name,
        handle: { kind: 'web', handle },
      };
    } catch (error) {
      if (isAbortError(error)) return null;
      throw error;
    }
  }

  return new Promise((resolve, reject) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.meinter,.json';
    input.hidden = true;
    let settled = false;

    const cleanup = () => {
      input.remove();
      window.removeEventListener('focus', onFocus);
    };

    const onFocus = () => {
      window.setTimeout(() => {
        if (!settled) {
          settled = true;
          cleanup();
          resolve(null);
        }
      }, 300);
    };

    input.addEventListener('change', async () => {
      settled = true;
      const file = input.files?.[0];
      cleanup();
      if (!file) {
        resolve(null);
        return;
      }
      try {
        resolve({ content: await file.text(), name: file.name });
      } catch (err) {
        reject(err);
      }
    });

    window.addEventListener('focus', onFocus, { once: true });
    document.body.append(input);
    input.click();
  });
}

export async function saveMeInterFile(
  content: string,
  existingHandle?: MeInterFileHandle,
  suggestedName = 'untitled.meinter',
  forceSaveAs = false,
): Promise<SavedMeInterFile | null> {
  const normalizedName = suggestedName.endsWith('.meinter')
    ? suggestedName
    : `${suggestedName.replace(/\.json$/i, '')}.meinter`;

  if (isTauriRuntime()) {
    const [{ save }, { writeTextFile }] = await Promise.all([
      import('@tauri-apps/plugin-dialog'),
      import('@tauri-apps/plugin-fs'),
    ]);
    const targetPath =
      !forceSaveAs && existingHandle?.kind === 'tauri'
        ? existingHandle.path
        : await save({
            defaultPath: normalizedName,
            filters: [{ name: 'meInter Document', extensions: ['meinter'] }],
          });
    if (!targetPath) return null;
    await writeTextFile(targetPath, content);
    return {
      name: basename(targetPath),
      handle: { kind: 'tauri', path: targetPath },
    };
  }

  const pickerWin = window as WindowWithFilePicker;
  if (pickerWin.showSaveFilePicker) {
    try {
      const handle =
        !forceSaveAs && existingHandle?.kind === 'web'
          ? existingHandle.handle
          : await pickerWin.showSaveFilePicker({
              suggestedName: normalizedName,
              types: [
                {
                  description: 'meInter Document',
                  accept: { 'application/json': ['.meinter', '.json'] },
                },
              ],
            });
      const writable = await handle.createWritable();
      await writable.write(content);
      await writable.close();
      return {
        name: handle.name,
        handle: { kind: 'web', handle },
      };
    } catch (error) {
      if (isAbortError(error)) return null;
      throw error;
    }
  }

  const blob = new Blob([content], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = normalizedName;
  document.body.append(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(url);
  return { name: normalizedName };
}

export async function readDroppedMeInterFile(file: File): Promise<OpenedMeInterFile> {
  return {
    content: await file.text(),
    name: file.name,
  };
}

function sanitizeCssVar(name: string): string {
  return name.trim().toLowerCase().replace(/[^a-z0-9_-]+/g, '-');
}

export function formatTokensAsCss(tokens: TokenRegistry): string {
  const lines: string[] = [':root {'];
  for (const [key, value] of Object.entries(tokens.color)) {
    lines.push(`  --color-${sanitizeCssVar(key)}: ${value};`);
  }
  for (const [key, value] of Object.entries(tokens.spacing)) {
    lines.push(`  --spacing-${sanitizeCssVar(key)}: ${value}px;`);
  }
  for (const [key, value] of Object.entries(tokens.radius)) {
    lines.push(`  --radius-${sanitizeCssVar(key)}: ${value}px;`);
  }
  for (const [key, value] of Object.entries(tokens.fontSize)) {
    lines.push(`  --font-size-${sanitizeCssVar(key)}: ${value}px;`);
  }
  lines.push('}');
  return lines.join('\n');
}
