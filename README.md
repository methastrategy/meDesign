<p align="center">
  <img src="./.github/assets/banner.webp" alt="meDesign Studio Banner" width="100%" />
</p>
<div align="center">
  <img src="./.github/assets/icon.png" alt="meDesign Studio Icon" width="84" height="84" />
  <h1>meDesign Studio</h1>
  <p><strong>Desktop Publishing, Editorial Layout & Print Pre-flight</strong></p>
  <p>ออกแบบ UI/UX Prototyping, ระบบ Design System และจัดวางหน้ากระดาษสิ่งพิมพ์</p>
  <p>
    [![Status](https://img.shields.io/badge/Status-Preview%20Shell%20v1.0.0-f59e0b?style=for-the-badge)](https://mecrafts.vercel.app/medesign/)
    <a href="https://mecrafts.vercel.app/medesign/"><img src="https://img.shields.io/badge/Web%20Studio-Open%20App-6366f1?style=for-the-badge&logo=vercel&logoColor=white" alt="Web Studio" /></a>
    <a href="https://github.com/methastrategy/meCraft"><img src="https://img.shields.io/badge/Monorepo-methastrategy%2FmeCraft-0f172a?style=for-the-badge&logo=github" alt="Monorepo" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-eab308?style=for-the-badge" alt="MIT License" /></a>
  </p>
</div>

> [!NOTE]
> **Preview Shell:** Currently a UI/UX workbench built on `@mecraft/studio-shell` and `@mecraft/ui-tokens`. Standalone Windows installers are not yet published for this preview studio.

---

## 📌 Overview

Grid-based page layout for magazines, multi-page posters, brochures, and CMYK print PDF export.

จัดวางหน้าบนกริดสำหรับนิตยสาร, โปสเตอร์หลายหน้า, โบรชัวร์ และส่งออก PDF สี CMYK

### ✨ Capabilities

| English | ภาษาไทย |
| :--- | :--- |
| 12-Column Modular Editorial Grid Engine | จัดเลย์เอาต์สิ่งพิมพ์บน Modular Grid 12 คอลัมน์ |
| CMYK FOGRA39 & Swatch Color Profiles | โปรไฟล์สีมาตรฐานงานพิมพ์ CMYK FOGRA39 |
| Master Pages & Linked Flow Text Frames | ระบบ Master Pages และเฟรมข้อความเชื่อมต่อกัน |
| Print Bleed, Margins & Slug Management | คุมระยะตัดตก Bleed และขอบกระดาษพิมพ์ |
| Standards-Compliant PDF/X-1a Publishing | ส่งออกไฟล์งานพิมพ์มาตรฐานสากล PDF/X-1a |

- **Supported Formats:** `INDD` · `IDML` · `PDF/X` · `EPS` · `SVG`
- **Privacy Standard:** 100% In-Device RAM Execution — zero cloud uploads, zero telemetry.
- **Repository Mirror:** [`methastrategy/meDesign`](https://github.com/methastrategy/meDesign) (synced from [`methastrategy/meCraft`](https://github.com/methastrategy/meCraft/tree/main/apps/medesign))

---

## 🛠️ Build & Development

This studio shares workspace packages (`@mecraft/core-bridge`, `@mecraft/ui-tokens`, `@mecraft/studio-shell`) from the main **meCraft** monorepo. To install dependencies and run locally, clone the monorepo:

```bash
git clone https://github.com/methastrategy/meCraft.git
cd meCraft
npm install

# Run Web Dev Server
npm run dev --workspace=@mecraft/medesign

# Typecheck
npm run typecheck --workspace=@mecraft/medesign
```

---

## 📄 License

Licensed under the **[MIT License](LICENSE)** — Copyright (c) 2026 Metha / methastrategy.
