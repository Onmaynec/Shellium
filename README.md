<p align="center"><img src="assets/shellium.png" alt="Shellium" width="520"></p>

# Shellium

**Твоя оболочка. Твои правила.**

Платформа персонализации командных оболочек Windows: CMD, Windows PowerShell и PowerShell 7.

**Текущий этап: v1.0.0-rc.4 — подготовка стабильного выпуска.** Поддерживаются установка для текущего пользователя, темы приглашения командной строки и фрагменты оформления Windows Terminal.

## Разработка

Все изменения проходят через отдельные ветки, Pull Requests и CI. См. [правила участия](CONTRIBUTING.md).

## История выпусков

Для всех 20 версий, начиная с v0.1.0-alpha.1, подготовлен реестр исходных коммитов и русскоязычных описаний для [GitHub Releases](https://github.com/Onmaynec/Shellium/releases). Публикация архива требует доступа на создание релизов. См. [восстановление истории выпусков](docs/RELEASE-HISTORY.md). Предварительные версии не являются стабильным выпуском.

## Загрузка и установка (Windows x64)

Используйте portable ZIP и файл SHA-256 из успешного [запуска GitHub Actions](https://github.com/Onmaynec/Shellium/actions) или раздела [релизов](https://github.com/Onmaynec/Shellium/releases), когда пакет будет опубликован. Проверьте архив, распакуйте его и запустите `.\Setup.ps1` в PowerShell. Rust не требуется. См. [руководство по распространению](docs/DISTRIBUTION.md).

## Диагностика кандидата на стабильный выпуск

Команда `shellium health --json --strict` проверяет конфигурацию без записи файлов. Условия выпуска, проверки совместимости Windows и производительности описаны в [матрице приёмки RC](docs/RELEASE-CANDIDATE.md) и [чек-листе стабильного выпуска](docs/PRODUCTION.md). Кандидат пока не является стабильным релизом.

## Сборка

Установите стабильную версию Rust через [rustup](https://rustup.rs/), затем выполните:

```sh
cargo build --release
cargo test --all-targets
```

В Windows исполняемый файл находится в `target\release\shellium.exe`. Артефакты сборки могут быть доступны в успешных [запусках GitHub Actions](https://github.com/Onmaynec/Shellium/actions).

## Использование

```sh
shellium --version
shellium doctor --json
shellium theme list
shellium theme preview cyberpunk
shellium theme preview matrix --ascii
shellium theme preview arctic --color always
shellium config validate --file examples/shellium.toml
shellium --config examples/shellium.toml theme preview
```

Доступны 13 встроенных тем, включая семь новых RGB-палитр. Предпросмотр использует демонстрационные данные пользователя, каталога и ветки. Автоматическое окрашивание отключается при перенаправлении вывода, NO_COLOR, простых терминалах и неизвестных хостах Windows. Явный параметр --color always выводит ANSI даже при перенаправлении.

## Сессия PowerShell

Из корня репозитория после сборки:

```powershell
Import-Module .\integrations\powershell\Shellium.psd1
Enable-Shellium -BinaryPath .\target\release\shellium.exe -Theme cyberpunk
Get-ShelliumSession
Enable-Shellium -BinaryPath .\target\release\shellium.exe -Theme matrix -Ascii
Disable-Shellium
```

Для загруженного артефакта CI укажите фактические пути к модулю и бинарнику. Если shellium.exe доступен в PATH, -BinaryPath можно опустить. Без -Theme используется TOML-конфигурация; -ConfigPath выбирает файл настроек. Для классических хостов используйте -Color Never, а -Color Always — только при поддержке ANSI. Сам импорт ничего не меняет. Удаление модуля восстанавливает прежнее приглашение, если оно по-прежнему принадлежит Shellium.

Подробнее: [интеграция PowerShell](docs/POWERSHELL.md).

## Сессия CMD

Из корня репозитория в cmd.exe после сборки:

```bat
set "SHELLIUM_CMD_THEME=cyberpunk"
call integrations\cmd\enable.cmd
target\release\shellium.exe cmd status
set "SHELLIUM_CMD_THEME=matrix"
call integrations\cmd\enable.cmd
call integrations\cmd\disable.cmd
```

Установите `SHELLIUM_CMD_COLOR=never` для обычного текста; `always` — только для хостов с ANSI. Удалите переменную темы, чтобы использовать настройки TOML. Clink не требуется. См. [интеграцию CMD](docs/CMD.md).

## Установка для текущего пользователя (Windows)

Из консоли PowerShell после сборки:

```powershell
.\installer\Manage-Shellium.ps1 -Action Plan -Shell PowerShell
.\installer\Manage-Shellium.ps1 -Action Install -Shell PowerShell
.\installer\Manage-Shellium.ps1 -Action Install -Shell Cmd
.\installer\Manage-Shellium.ps1 -Action Status -Shell Cmd
.\installer\Manage-Shellium.ps1 -Action Uninstall -Shell PowerShell
.\installer\Manage-Shellium.ps1 -Action Uninstall -Shell Cmd
```

Установка PowerShell выполняется отдельно для каждой необходимой редакции. CMD запускается через ярлык Shellium CMD в меню «Пуск», а не через глобальный AutoRun. Ограничения и восстановление описаны в [руководстве по установке](docs/INSTALLATION.md).

## Движок тем 0.2

```powershell
shellium theme list
shellium theme show ocean
shellium theme capabilities ocean
shellium theme new my-theme my-theme.toml --from ocean
shellium theme preview ocean --color always
shellium theme validate examples/developer.theme.toml
shellium theme import examples/developer.theme.toml
shellium theme apply developer
shellium profile create work --theme developer --ascii
shellium profile switch work
shellium theme reset
```

Если бинарник не в PATH, укажите путь к нему. Apply/switch сохраняют отдельный активный выбор; для применения повторно включите оболочку или откройте новую сессию. Пользовательские темы и профили — локальные данные TOML, не скрипты. Схема и ограничения оболочек: [движок тем](docs/THEMES.md). Для обновления старых alpha-установок необходимо удаление и повторная установка.

## Оформление терминала 0.3

Восемь встроенных пресетов хоста и пользовательские шаблоны. Тема приглашения и профиль Windows Terminal независимы.

```cmd
target\release\shellium.exe terminal list
target\release\shellium.exe terminal detect
target\release\shellium.exe terminal preview ocean
target\release\shellium.exe terminal install ocean --shell cmd
target\release\shellium.exe terminal install violet --shell powershell
target\release\shellium.exe terminal status ocean --shell cmd
target\release\shellium.exe terminal remove ocean --shell cmd
target\release\shellium.exe startup preview developer
target\release\shellium.exe startup enable developer
```

Откройте Windows Terminal и выберите новый профиль Shellium. Для CMD с установленным приглашением и стартовым экраном сначала установите адаптер CMD, затем используйте `terminal install ocean --shell cmd --integrated` вместо обычной установки. Для PowerShell установите профиль текущего пользователя штатным установщиком. Старые установки, не содержащие нового механизма приветствия, требуют переустановки. См. [оформление и приветствие](docs/TERMINAL.md).

## Контекст разработчика 0.4

```powershell
.\target\release\shellium.exe context inspect --json
.\target\release\shellium.exe context tools
.\target\release\shellium.exe context tools --versions
.\target\release\shellium.exe context git --trusted
.\target\release\shellium.exe system --cpu --json
Enable-Shellium -BinaryPath .\target\release\shellium.exe -Theme workbench
Update-ShelliumContext
```

Тема workbench отображает доступные динамические сегменты проекта и системы в PowerShell. Нативный CMD пропускает неподдерживаемые сегменты. Запуск инструментов и полный статус Git выполняются только явно. Подробнее: [контекст разработчика](docs/CONTEXT.md).

Единая настройка PowerShell: ` .\installer\Setup-Workspace.ps1 -Action Plan -Shell PowerShell`, затем после проверки плана — `-Action Install`. Для CMD используйте `-Shell Cmd`. Ранние установленные версии требуют удаления и повторной установки.

## Умная оболочка 0.5

В сессии PowerShell с включённым актуальным модулем Shellium:

```powershell
Save-ShelliumBookmark work
Jump-Shellium work
Enable-ShelliumSmart
Get-ShelliumSmartStatus
Get-ShelliumHistoryStats
Measure-ShelliumPrompt
```

CLI поддерживает каталоги закладок, избранного и алиасов. Дополнительные прогнозы PSReadLine и вставка избранного никогда не выполняют сохранённый текст автоматически. Дополнительный Lua-адаптер Clink предоставляет автодополнение CMD. Команды, правила контекста и ограничения: [продуктивность](docs/PRODUCTIVITY.md).

## Интерактивная Studio 0.6

Studio позволяет редактировать темы приглашения, RGB-палитры, сегменты, оформление терминала и приветствия; управлять профилями, продуктивностью, импортом и экспортом, диагностикой. Запись требует явного подтверждения. Классическое номерное меню открывается через `shellium studio --classic`. См. [руководство Studio](docs/STUDIO.md).

## Движок оформления 0.6.2

Русскоязычная Studio, управляемое интерактивное приветствие, оформленная системная информация, настройки клавиш PSReadLine и явный мост между оболочками. См. [удобство работы](docs/EXPERIENCE.md) и [движок оформления](docs/PRESENTATION.md).

## Визуальное окружение 0.6.3

Постоянные визуальные настройки, маршрутизация интерактивного ввода PSReadLine без подмены нативных команд, ограниченное дерево файлов и итог сборки Cargo. См. [визуальные настройки](docs/VISUAL.md).

## Studio 2.0 (0.6.4)

`shellium studio` открывает полноэкранное меню со стрелками и живым RGB-редактором. `--classic` возвращает прежние меню. Фиксированные межоболочечные рецепты доступны через `shellium bridge plan/run`, добавлены постоянные настройки клавиш, отчёт по дискам и управляемое обновление `Upgrade`. См. [Studio 2.0](docs/STUDIO2.md).

## Единое окружение 0.6.5

Поисковая палитра команд (F2), системный монитор, анализ сигнатур оболочек, постоянные режимы Tab и панель активации профилей. См. [единое окружение](docs/UNIFIED.md).

## SDK расширений 0.7.0

Декларативные локальные пакеты команд-справок, тем и визуальных пресетов. Установка выполняется в выключенном состоянии; затем требуется просмотр и явное одобрение. Запустите `shellium plugin --help` или откройте Studio → Расширения. См. [SDK расширений](docs/EXTENSIONS.md) и [пример пакета](examples/extensions/dev-workbench.toml).

## Конфигурация

Необязательный файл по умолчанию: `%LOCALAPPDATA%\Shellium\shellium.toml`. Shellium не создаёт его автоматически. См. [пример](examples/shellium.toml). При отсутствии файла используются встроенные значения; некорректная конфигурация вызывает явную ошибку. Явно указанный файл должен существовать. Диагностика возвращает JSON и код 1 для недействительной или нечитаемой конфигурации.

## Язык документации

Основной язык документации проекта — русский. README, история изменений, руководства, архитектура и дорожная карта поддерживаются на русском языке. Имена команд, параметры CLI, поля конфигурации, программные интерфейсы и технические идентификаторы сохраняются в оригинале для совместимости.

## Область применения и разработка

Shellium изменяет приглашение PowerShell или CMD только при явном включении в сессии. Сессионная активация не редактирует профили. Явная установка может добавить управляемый блок профиля или ярлык; оформление устанавливает отдельные фрагменты Terminal. Нет изменений реестра, фоновой службы, телеметрии и выполнения команд из тем. Целевая платформа — Windows x64; Linux CI проверяет переносимую часть ядра. Установка для текущего пользователя доступна через установщик PowerShell.

См. [архитектуру](docs/ARCHITECTURE.md), [дорожную карту](docs/ROADMAP.md) и [историю изменений](CHANGELOG.md). Предложенная лицензия MIT пока не утверждена.

Shellium — независимый проект, не связанный с Microsoft или одноимёнными проектами.
