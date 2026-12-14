import type { StudioShell } from '@mecraft/studio-shell';
import type { CanvasController } from '../canvas/canvas-controller.js';
import { downloadBlob, downloadText, renderSvgToPngBlob } from '../storage/export-png.js';
import { formatTokensAsCss } from '../storage/meinter-file.js';
import './panels.css';

type ExportFormat = 'svg' | 'png' | 'html' | 'tailwind' | 'tokens';

const FORMAT_META: Record<ExportFormat, { label: string; ext: string; mime: string }> = {
  svg: { label: 'SVG', ext: 'svg', mime: 'image/svg+xml;charset=utf-8' },
  png: { label: 'PNG', ext: 'png', mime: 'image/png' },
  html: { label: 'HTML + CSS', ext: 'html', mime: 'text/html;charset=utf-8' },
  tailwind: { label: 'Tailwind', ext: 'html', mime: 'text/html;charset=utf-8' },
  tokens: { label: 'CSS Tokens', ext: 'css', mime: 'text/css;charset=utf-8' },
};

export function openExportModal(
  shell: StudioShell,
  canvas: CanvasController,
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void,
): void {
  const snap = canvas.getSnapshot();
  if (!snap) {
    notify('Canvas is still loading', 'info');
    return;
  }

  const baseName = (snap.fileName ?? 'meinter-design').replace(/\.(meinter|json)$/i, '');
  let activeFormat: ExportFormat = 'svg';
  let pngScale = 2;

  const body = document.createElement('div');
  body.className = 'meinter-export-body';

  const tabs = document.createElement('div');
  tabs.className = 'meinter-export-tabs';

  const stage = document.createElement('div');
  stage.className = 'meinter-export-stage';

  const footer = document.createElement('div');
  footer.className = 'meinter-export-footer';

  const getCode = (fmt: Exclude<ExportFormat, 'png'>): string => {
    switch (fmt) {
      case 'svg': return canvas.exportSvg();
      case 'html': return canvas.exportHtmlCss();
      case 'tailwind': return canvas.exportTailwind();
      case 'tokens': return formatTokensAsCss(snap.doc.tokens);
    }
  };

  const renderStage = () => {
    tabs.querySelectorAll<HTMLButtonElement>('.meinter-btn').forEach((btn) => {
      const isActive = btn.dataset.fmt === activeFormat;
      btn.classList.toggle('meinter-btn-accent', isActive);
    });

    stage.innerHTML = '';
    footer.innerHTML = '';

    if (activeFormat === 'png') {
      const svg = canvas.exportSvg();
      const preview = document.createElement('div');
      preview.className = 'meinter-export-preview';
      preview.innerHTML = svg;

      const scaleRow = document.createElement('div');
      scaleRow.className = 'meinter-color-row';
      const label = document.createElement('span');
      label.className = 'meinter-field-label';
      label.textContent = 'Scale:';
      const scaleSelect = document.createElement('select');
      scaleSelect.className = 'meinter-select';
      scaleSelect.style.width = '96px';
      for (const s of [1, 2, 3]) {
        const opt = document.createElement('option');
        opt.value = String(s);
        opt.textContent = `${s}x`;
        opt.selected = s === pngScale;
        scaleSelect.append(opt);
      }
      scaleSelect.addEventListener('change', () => {
        pngScale = Number(scaleSelect.value) || 2;
      });
      scaleRow.append(label, scaleSelect);
      stage.append(preview, scaleRow);

      const dlBtn = document.createElement('button');
      dlBtn.type = 'button';
      dlBtn.className = 'meinter-btn meinter-btn-accent';
      dlBtn.textContent = 'Download PNG';
      dlBtn.addEventListener('click', async () => {
        try {
          const blob = await renderSvgToPngBlob(svg, pngScale);
          downloadBlob(blob, `${baseName}@${pngScale}x.png`);
          notify(`Exported ${baseName}@${pngScale}x.png`, 'success');
        } catch (err) {
          notify(`PNG export failed: ${err instanceof Error ? err.message : String(err)}`, 'error');
        }
      });
      footer.append(dlBtn);
      return;
    }

    const fmt = activeFormat;
    let code = '';
    try {
      code = getCode(fmt);
    } catch (err) {
      code = `Export error: ${err instanceof Error ? err.message : String(err)}`;
    }

    const pre = document.createElement('pre');
    pre.className = 'meinter-export-code';
    pre.textContent = code;
    stage.append(pre);

    const copyBtn = document.createElement('button');
    copyBtn.type = 'button';
    copyBtn.className = 'meinter-btn';
    copyBtn.textContent = 'Copy Code';
    copyBtn.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(code);
        notify(`Copied ${FORMAT_META[fmt].label} to clipboard`, 'success');
      } catch {
        notify('Clipboard unavailable in this context', 'info');
      }
    });

    const dlBtn = document.createElement('button');
    dlBtn.type = 'button';
    dlBtn.className = 'meinter-btn meinter-btn-accent';
    dlBtn.textContent = `Download .${FORMAT_META[fmt].ext}`;
    dlBtn.addEventListener('click', () => {
      downloadText(code, `${baseName}.${FORMAT_META[fmt].ext}`, FORMAT_META[fmt].mime);
      notify(`Exported ${baseName}.${FORMAT_META[fmt].ext}`, 'success');
    });

    footer.append(copyBtn, dlBtn);
  };

  for (const fmt of Object.keys(FORMAT_META) as ExportFormat[]) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'meinter-btn';
    btn.dataset.fmt = fmt;
    btn.textContent = FORMAT_META[fmt].label;
    btn.addEventListener('click', () => {
      activeFormat = fmt;
      renderStage();
    });
    tabs.append(btn);
  }

  body.append(tabs, stage);
  renderStage();

  shell.modal({
    title: 'Export Design',
    size: 'lg',
    body,
    footer,
  });
}
