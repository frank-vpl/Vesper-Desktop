<div align="center">

[English](README.md) · [فارسی](README.fa.md) · [中文](README.zh.md) · [Русский](README.ru.md)

<img src="docs/brand/vesper.svg" width="120" alt="Vesper VPS logo" />

# Vesper VPS Desktop

**Нативный настольный менеджер SSH и VPS для Windows, Linux и macOS — флот серверов, терминал, SFTP, туннели и зашифрованное хранилище учётных данных, без аккаунта и облака.**
- Панель метрик Linux, загружающаяся при открытии, и кликабельная навигация по пути SFTP
- Учётные данные с приватным ключом можно вставить или загрузить из файла ключа; пароль входа в хранилище можно отключить в настройках (по умолчанию включён)

[![Latest release](https://img.shields.io/github/v/release/frank-vpl/Vesper-Desktop?style=for-the-badge&label=Latest%20release&color=101719)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/frank-vpl/Vesper-Desktop/total?style=for-the-badge&label=Downloads&color=73E2BE)](https://github.com/frank-vpl/Vesper-Desktop/releases)
[![Platforms](https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-Universal-101719?style=for-the-badge)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=for-the-badge)](LICENSE)

[![Stars](https://img.shields.io/github/stars/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/stargazers)
[![Forks](https://img.shields.io/github/forks/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/forks)
[![Issues](https://img.shields.io/github/issues/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/issues)
[![Last commit](https://img.shields.io/github/last-commit/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/commits)

[Скачать](https://github.com/frank-vpl/Vesper-Desktop/releases/latest) · [Начало работы](docs/Getting-Started.md) · [Документация](docs/README.md) · [Изменения](CHANGELOG.md) · [Обсуждения](https://github.com/frank-vpl/Vesper-Desktop/discussions)

</div>

---

## Главное

- **Сначала флот** — поиск, избранное, группы, заметки, значки ОС и быстрый разбор SSH-адресов
- **Настоящие SSH-сеансы** — несколько сеансов, пароль и закрытый ключ, строгая проверка ключа хоста с подтверждением отпечатка при первом подключении
- **Терминал и SFTP** — терминал xterm.js с поиском и сниппетами, а также просмотр, загрузка, скачивание, переименование, копирование, перемещение и удаление по SFTP
- **Зашифрованное хранилище** — учётные данные под парольной фразой, генерация RSA и зашифрованные резервные копии, совместимые с Vesper VPS для Android
- Toast-подтверждение при копировании сниппетов, публичных ключей и выделенного текста терминала
- **Без аккаунта, рекламы, аналитики и облака** — серверы и секреты остаются на вашем компьютере
- **8 языков** — английский, персидский и арабский с RTL, упрощённый китайский, русский, турецкий, немецкий и французский
- **43 темы терминала** — светлые и тёмные палитры, живые настройки внешнего вида и скрытие IP в списках

## Скриншоты

|  |  |
| --- | --- |
| ![Список серверов в тёмной теме](docs/screenshots/fleet-dark.jpg) | ![SSH-терминал в тёмной теме](docs/screenshots/terminal-dark.jpg) |
| **Серверы — тёмная тема** | **Терминал — тёмная тема** |
| ![Файловый менеджер SFTP](docs/screenshots/sftp.jpg) | ![Панель метрик Linux](docs/screenshots/metrics.jpg) |
| **Файловый менеджер SFTP** | **Панель метрик** |
| ![Список серверов в светлой теме](docs/screenshots/fleet-light.jpg) | ![Полноэкранный терминал в светлой теме](docs/screenshots/terminal-light.jpg) |
| **Серверы — светлая тема** | **Терминал — светлая тема** |

## Возможности

### Флот и подключение

- Создание, редактирование и удаление серверов с поиском, избранным, группами, сортировкой и заметками
- Быстрое подключение вставкой SSH-команды или адреса
- Несколько SSH-сеансов с паролем или SSH-ключом
- Подтверждение SHA-256 отпечатка при первом подключении и строгая проверка далее; изменённый ключ блокируется и никогда не заменяется молча
- Управление известными хостами и ограниченная история активности без журнала команд

### Терминал, файлы и туннели

- Полные сеансы терминала с поиском по выводу, отключаемым автодополнением из истории, сниппетами и 43 темами
- Просмотр и поиск SFTP, создание папок, загрузка и скачивание нескольких файлов с прогрессом и отменой
- Переименование, копирование, перемещение и удаление удалённых файлов и папок с подтверждением опасных действий
- Метрики Linux по запросу: дистрибутив, ядро, архитектура, аптайм, CPU, нагрузка, память, swap, диск и сеть
- Локальный TCP SSH port forwarding с добавлением и удалением во время подключения

### Хранилище, резервные копии и приватность

- Локальное хранилище с парольной фразой не короче 12 символов; пароли и закрытые ключи зашифрованы при хранении
- Генерация RSA с копируемым открытым ключом, учётные данные пароля и закрытого ключа
- Экспорт и восстановление зашифрованной резервной копии, включая импорт Android Vesper
- Скрытие IP в списках, необязательная защита содержимого экрана и блокировка хранилища
- Без аккаунта, рекламы, аналитики и облачной зависимости

### Интерфейс

- Флот, сеансы, инструменты и настройки рабочего стола в одном пространстве
- Поддержка RTL для персидского и арабского; адреса и вывод терминала остаются LTR
- Сборки Windows x64, Linux x86_64 и macOS Universal для Apple Silicon и Intel
- Компаньон [Vesper VPS для Android](https://github.com/frank-vpl/Vesper-VPS) с той же идентичностью, темами и форматом резервных копий

## Скачать

Скачайте последнюю сборку из [GitHub Releases](https://github.com/frank-vpl/Vesper-Desktop/releases/latest). Сборки Windows не подписаны, macOS подписаны ad-hoc, поэтому ОС может запросить подтверждение при первом запуске.

| Build |  |
| --- | --- |
| **Windows x64 Setup** | Установщик с необязательным ярлыком на рабочем столе для 64-битной Windows |
| **Windows x64 Portable** | Переносимый ZIP для 64-битной Windows |
| **Linux x86_64 AppImage** | Переносимый AppImage для 64-битного Linux |
| **Linux x86_64 .deb** | Пакет Debian/Ubuntu |
| **Linux x86_64 .rpm** | Пакет Fedora/RHEL/openSUSE |
| **Linux x86_64 .tar.gz** | Переносимый архив; нужны библиотеки GTK/WebKitGTK |
| **macOS Universal .dmg** | Образ диска с Apple Silicon (ARM64) и Intel (x86_64) |
| **macOS Universal .zip** | ZIP с Universal-приложением |

> Перед установкой сверьте загрузку с `SHA256SUMS.txt`, публикуемым с каждым релизом.

## Начало работы

1. **Скачайте** сборку для своей платформы из [последнего релиза](https://github.com/frank-vpl/Vesper-Desktop/releases/latest).
2. **Создайте хранилище** с локальной парольной фразой не короче 12 символов и храните её надёжно — восстановить её нельзя.
3. **Добавьте учётные данные и сервер**, затем независимо проверьте SHA-256 отпечаток хоста при первом подключении.

## Статус проекта

Vesper VPS Desktop активно разрабатывается публично. Сначала тестируйте на некритичных серверах и сообщайте ОС, версию и архитектуру. Совместимость терминала зависит от удалённой оболочки и программы; поведение продвинутых TUI стоит проверить в вашем сценарии.

## Сборка из исходников

Требуется Rust stable. Для Linux также нужны пакеты разработки GTK 3, WebKitGTK 4.1, OpenSSL, libxdo, Ayatana AppIndicator и D-Bus. Windows использует MSVC, WebView2 и NSIS. Упаковка macOS использует инструменты Xcode и создаёт Universal-приложение.

```bash
cargo test --locked
cargo build --release --locked
```

## Технологии

- **Интерфейс** — Rust · Dioxus Desktop · xterm.js
- **SSH** — libssh2 через ssh2 · SFTP · локальный port forwarding
- **Хранение** — зашифрованное локальное хранилище · ключи из парольной фразы · совместимые с Android резервные копии
- **Сборка** — Cargo · GitHub Actions · NSIS · Universal-упаковка macOS

## Разработчик

**Hossein Pira** — Telegram [@h3dev](https://t.me/h3dev) · GitHub [@frank-vpl](https://github.com/frank-vpl) · h3dev.pira@gmail.com

## Лицензия

Vesper VPS Desktop — свободное ПО под [GNU General Public License v3.0](LICENSE). Сторонние компоненты и лицензии перечислены в [licenses/README.md](licenses/README.md).
