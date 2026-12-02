# StatCraft v0.4.11

[English](#english) | [Русский](#русский)

---

<a name="english"></a>
## English

StatCraft v0.4.11 introduces **official Windows ARM64 (`aarch64-pc-windows-msvc`) release builds**, expanding native support for Windows on ARM devices (Snapdragon / Copilot+ PCs), alongside **CodeRabbit** AI pull-request reviews and **SonarQube Cloud** continuous static analysis & coverage tracking.

### 🖥️ Native Windows ARM64 Support (`aarch64-pc-windows-msvc`)
* **Automated ARM64 Cross-Compilation in CI & Releases:**
  * Every GitHub Release now automatically builds and publishes both **Windows ARM64 Portable (`statcraft-windows-arm64.zip`)** and a native **Windows ARM64 Installer (`statcraft-windows-arm64-installer.exe`)** alongside existing Windows x64, macOS (ARM64 / Intel), and Linux (x64) packages.
  * Parameterized `packaging/windows/installer.iss` with `ArchitecturesAllowed=arm64` / `ArchitecturesInstallIn64BitMode=arm64` for native ARM64 installation without x64 emulation overhead.
  * Added a dedicated `check-windows-arm64` job to `.github/workflows/ci.yml` to verify `aarch64-pc-windows-msvc` compilation on every Pull Request.
* **Website Download & Architecture Detection:**
  * Added Windows ARM64 `.exe` installer and `.zip` portable options to the website download selector (`website/`), with automatic Chromium `userAgentData` architecture detection for Windows ARM64 visitors.

### 🛡️ Automated Quality Gates: CodeRabbit & SonarQube Cloud
* **CodeRabbit AI Reviews (`.coderabbit.yaml`):** Configured automated Pull Request reviews aligned with StatCraft's Safe Rust, Zero-Panic, `DialogKit`, Zero-Hardcode i18n, and Vector-First UI standards.
* **SonarQube Cloud (`.github/workflows/sonarcloud.yml` & `sonar-project.properties`):** Integrated CI-based static analysis uploading `cargo clippy` diagnostics and `cargo-llvm-cov` LCOV test coverage reports to `sonarcloud.io/dashboard?id=kobaltgit_StatCraft`.

### 📋 Full Changelog for v0.4.11
```markdown
## [0.4.11] - 2026-12-02

### Added
- **Windows ARM64 Release Builds (`aarch64-pc-windows-msvc`):** Automated cross-compilation in `release.yml`, parameterized Inno Setup ARM64 installer (`installer.iss`), PR cross-check in `ci.yml`, and website download matrix + Chromium UA-CH ARM64 detection.
- **CodeRabbit & SonarQube Cloud:** Added `.coderabbit.yaml`, `sonar-project.properties`, `.github/workflows/sonarcloud.yml` (Clippy JSON + `cargo-llvm-cov` LCOV), and README status badges.
```

---

<a name="русский"></a>
## Русский

Релиз StatCraft v0.4.11 добавляет **официальные сборки для Windows ARM64 (`aarch64-pc-windows-msvc`)**, обеспечивая нативную работу на устройствах Windows on ARM (Snapdragon / Copilot+ PC) без эмуляции x64, а также подключает **CodeRabbit** для автоматического ревью Pull Request'ов и **SonarQube Cloud** для непрерывного статического анализа и учёта покрытия тестами.

### 🖥️ Нативная поддержка Windows ARM64 (`aarch64-pc-windows-msvc`)
* **Автоматическая кросс-компиляция под ARM64 в CI и релизах:**
  * В каждый релиз на GitHub теперь автоматически включаются **портативная сборка (`statcraft-windows-arm64.zip`)** и нативный **установщик Windows ARM64 (`statcraft-windows-arm64-installer.exe`)** наряду со сборками для Windows x64, macOS (ARM64 / Intel) и Linux (x64).
  * Сценарий `packaging/windows/installer.iss` параметризован для нативной установки на ARM64 (`ArchitecturesAllowed=arm64`, `ArchitecturesInstallIn64BitMode=arm64`).
  * В `.github/workflows/ci.yml` добавлена джоба `check-windows-arm64`, проверяющая компиляцию под `aarch64-pc-windows-msvc` на каждом Pull Request'е.
* **Обновление сайта и автоопределение архитектуры:**
  * В выпадающее меню загрузок на сайте (`website/`) добавлены варианты для Windows ARM64 (`.exe` и `.zip`), а также автоопределение архитектуры ARM64 в Chromium-браузерах через `navigator.userAgentData`.

### 🛡️ Интеграция CodeRabbit и SonarQube Cloud
* **CodeRabbit (`.coderabbit.yaml`):** Настроено автоматическое ревью Pull Request'ов с проверкой правил Safe Rust, Zero-Panic, `DialogKit`, Zero-Hardcode i18n и Vector-First UI.
* **SonarQube Cloud (`.github/workflows/sonarcloud.yml` и `sonar-project.properties`):** Подключён CI-анализ с выгрузкой диагностики `cargo clippy` и покрытия тестами `cargo-llvm-cov` (LCOV) в проект `kobaltgit_StatCraft`, а также добавлены статусные бейджи в README.

### 📋 Полный список изменений v0.4.11
```markdown
## [0.4.11] - 2026-12-02

### Added
- **Сборки Windows ARM64 (`aarch64-pc-windows-msvc`):** Кросс-компиляция в `release.yml`, параметризация Inno Setup (`installer.iss`), проверка PR в `ci.yml`, матрица загрузок и автоопределение ARM64 на сайте.
- **CodeRabbit и SonarQube Cloud:** Конфигурации `.coderabbit.yaml`, `sonar-project.properties`, workflow `.github/workflows/sonarcloud.yml` (`clippy` + `cargo-llvm-cov`) и бейджи качества в README.
```
