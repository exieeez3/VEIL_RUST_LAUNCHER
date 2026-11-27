<div align="center">
  <img src="assets/logo.png" alt="VEIL RUST Logo" width="88" />
  <h1>VEIL RUST Launcher</h1>
  <p>Нативный автономный Windows-лаунчер для <strong>VEIL RUST (Devblog 282)</strong> на чистом Rust + <code>egui</code> / <code>eframe</code> (<code>OpenGL</code>).</p>

  <p>
    <img src="https://img.shields.io/badge/Version-1.0-0f172a?style=flat-square" alt="Version 1.0" />
    <img src="https://img.shields.io/badge/Platform-Windows%20x64-0f172a?style=flat-square" alt="Windows x64" />
    <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui%20(OpenGL)-0f172a?style=flat-square" alt="Rust + egui OpenGL" />
    <img src="https://img.shields.io/badge/Dependencies-Zero%20(No%20WebView2%20%2F%20No%20VC%2B%2B)-10b981?style=flat-square" alt="Zero Dependencies" />
    <img src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square" alt="MIT License" />
  </p>

  <p>
    <a href="https://veilrust.gamestores.app/">Магазин</a> •
    <a href="https://t.me/VEILRUST">Telegram</a> •
    <a href="https://vk.com/veilrust">ВКонтакте</a> •
    <a href="https://discord.com/invite/7yXJw6WtF3">Discord</a>
  </p>
</div>

---

## Скриншоты

<p align="center">
  <img src="assets/screenshots/screen-1.jpg" alt="VEIL RUST Launcher — главный экран 1" width="100%" />
</p>
<p align="center">
  <img src="assets/screenshots/screen-2.jpg" alt="VEIL RUST Launcher — главный экран 2" width="49%" />
  <img src="assets/screenshots/screen-3.jpg" alt="VEIL RUST Launcher — главный экран 3" width="49%" />
</p>

---

## Возможности

- **Полная автономность (Zero Dependencies)** — написан на чистом Rust + `eframe`/`egui` (`glow` / `opengl32.dll`). Не требует WebView2, Microsoft Edge, `.NET` или `Visual C++ Redistributable` — запускается на любой чистой или урезанной Windows 10/11 (включая LTSC / Ghost Spectre / ReviOS).
- **Автоматическая проверка и обновление клиента** — при запуске и по кнопке «Проверить файлы» лаунчер запрашивает `/api/manifest`, сверяет MD5-хэш каждого файла (с отображением скорости в `МБ/с`) и докачивает недостающие или повреждённые файлы с проверкой целостности.
- **Автообновление лаунчера** — проверка новых версий с GitHub Releases при запуске и по кнопке в настройках с автоматической подменой `.exe`.
- **Зеркала с автопереключением** — поддержка серверов **Россия** (`185.189.255.151:9080`) и **Нидерланды** (`95.81.101.115:9080`) с автоматическим резервированием через `/api/health`.
- **Живой онлайн серверов** — отображение текущего онлайна **MAIN** (`194.93.2.117:35000`) и **COMBAT** (`194.93.2.117:35010`) по UDP-протоколу Valve `A2S_INFO`.
- **Гибкие параметры запуска** — автоопределение папки `RustClient.exe` (включая вложенные подпапки) и объёма ОЗУ (`GlobalMemoryStatusEx`), пресеты (`4 ГБ`, `6–8 ГБ`, `Макс FPS`, `Очистить`) и выставление приоритета `HIGH_PRIORITY_CLASS` для `-high`.
- **Современный интерфейс** — стартовое интро со звуком (`winmm.dll`), светлая / тёмная / системная тема, локализация **RU / EN**, 18 встроенных фонов с плавным слайд-шоу и карусель фактов о сервере.

---

## Быстрый старт

1. Скачай готовый автономный файл **`VEIL_RUST_Launcher.exe`** со страницы [Releases](https://github.com/exieeez3/VEIL_RUST_LAUNCHER/releases).
2. Запусти `VEIL_RUST_Launcher.exe` — все шрифты, обои и иконки уже вшиты внутрь одного `.exe`.
3. При необходимости укажи папку с игрой в настройках (`⚙ → Игра и загрузка → Обзор`).

---

## Сборка из исходников

```powershell
cargo build --release
```

Готовый автономный файл появится по пути:
```text
target/release/veil-rust-launcher.exe
```

---

## Структура проекта

```text
VEIL_RUST_LAUNCHER/
├── src/
│   ├── main.rs                 # Точка входа, окно без рамок и шрифты
│   ├── ui.rs                   # Интерфейс на egui (интро, главный экран, настройки)
│   ├── backend.rs              # A2S_INFO, MD5-проверка, загрузчик, автообновление
│   ├── config.rs               # Конфиг, автоопределение игры/ОЗУ, запуск RustClient.exe
│   ├── icons.rs                # Векторные иконки на egui::Painter
│   ├── audio.rs                # Синтез звука интро через системный winmm.dll
│   └── i18n.rs                 # Локализация RU / EN и факты о проекте
├── assets/                     # Шрифты, иконки, 18 фонов и скриншоты README
├── build.rs                    # Вшивание Windows-иконки (.ico)
├── Cargo.toml
└── LICENSE                     # Лицензия MIT
```

---

## Лицензия

Проект распространяется под лицензией [MIT](LICENSE).
