<div align="center">
  <img src="assets/logo.png" alt="VEIL RUST Logo" width="88" />
  <h1>VEIL RUST Launcher</h1>
  <p>Нативный Windows-лаунчер для <strong>VEIL RUST (Devblog 282)</strong> на базе Rust и Tauri v2.</p>

  <p>
    <img src="https://img.shields.io/badge/Version-1.0-0f172a?style=flat-square" alt="Version 1.0" />
    <img src="https://img.shields.io/badge/Platform-Windows%20x64-0f172a?style=flat-square" alt="Windows x64" />
    <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20Tauri%20v2-0f172a?style=flat-square" alt="Rust + Tauri v2" />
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

- **Автоматическая проверка и обновление клиента** — при запуске и по кнопке «Проверить файлы» лаунчер запрашивает `/api/manifest`, сверяет MD5-хэш каждого файла (с отображением скорости в `МБ/с`) и докачивает недостающие или повреждённые файлы с проверкой целостности.
- **Автообновление лаунчера** — проверка новых версий с GitHub Releases при запуске и по кнопке в настройках.
- **Зеркала с автопереключением** — поддержка серверов **Россия** (`185.189.255.151:9080`) и **Нидерланды** (`95.81.101.115:9080`). Если выбранное зеркало не отвечает на `/api/health`, лаунчер автоматически переключается на резервное.
- **Живой онлайн серверов** — отображение текущего онлайна **MAIN** (`194.93.2.117:35000`) и **COMBAT** (`194.93.2.117:35010`) по UDP-протоколу Valve `A2S_INFO`.
- **Гибкие параметры запуска** — автоопределение папки `RustClient.exe` и объёма ОЗУ (`GlobalMemoryStatusEx`), быстрые пресеты (`4 ГБ`, `6–8 ГБ`, `Макс FPS`, `Очистить`), поддержка приоритета `-high` и сохранение конфигурации в `%LOCALAPPDATA%\VeilLauncher\launcher_config.json`.
- **Современный интерфейс** — стартовое интро, светлая / тёмная / системная тема, локализация **RU / EN**, 18 встроенных фонов с плавным слайд-шоу и карусель реальных фактов о сервере.

---

## Быстрый старт

1. Скачай готовый автономный файл **`VEIL_RUST_Launcher.exe`** со страницы [Releases](https://github.com/exieeez3/VEIL_RUST_LAUNCHER/releases).
2. Запусти `VEIL_RUST_Launcher.exe` — все ресурсы (интерфейс, обои, иконка) уже вшиты внутрь `.exe`.
3. При необходимости укажи папку с игрой в настройках (`⚙ → Игра и загрузка → Обзор`).

---

## Сборка из исходников

### Требования
- Windows 10 / 11 (x64) с WebView2
- [Rust](https://rustup.rs/) с таргетом **`stable-x86_64-pc-windows-msvc`** (GNU-таргет линковал `WebView2Loader.dll` динамически, из-за чего одиночный `.exe` не запускался без DLL рядом)

### Команды сборки
```powershell
cd src-tauri
cargo build --release --target x86_64-pc-windows-msvc
```

Готовый автономный исполняемый файл появится по пути:
```text
src-tauri/target/x86_64-pc-windows-msvc/release/veil-rust-launcher.exe
```

---

## Структура проекта

```text
VEIL_RUST_LAUNCHER/
├── index.html                  # Интерфейс лаунчера (HTML / CSS / JS)
├── dist/                       # Статический бандл, вшиваемый в .exe
├── assets/                     # Логотип, 18 фонов и скриншоты README
├── src-tauri/
│   ├── src/main.rs             # Rust-бэкенд (A2S_INFO, MD5-проверка, загрузчик, IPC)
│   ├── capabilities/           # Права оконного API Tauri v2
│   ├── icons/                  # Иконки приложения (.ico / .png)
│   ├── Cargo.toml
│   └── tauri.conf.json
└── LICENSE                     # Лицензия MIT
```

---

## Лицензия

Проект распространяется под лицензией [MIT](LICENSE).
