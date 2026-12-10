# Presentation Engine 0.6.2

В интерактивном Windows PowerShell / PowerShell 7 после Enable-Shellium и Enable-ShelliumPresentation доступны короткие команды systeminfo, ipconfig, tasklist, shellium. Обёртки первых трёх показывают отчёт только при простом самостоятельном вызове без аргументов. Для скриптов, конвейеров, перенаправления и строгой совместимости всегда вызывайте исходный .exe. Отчёты ipconfig и tasklist являются сокращёнными представлениями, не копиями системного вывода. tasklist показывает 20 процессов по объёму рабочей памяти.

Явные команды:
- Show-ShelliumSystemInfo [-AsObject] [-NoAnimation]
- Show-ShelliumDirectory [-Path PATH] [-Force]
- Show-ShelliumNetwork [-AsObject]
- Show-ShelliumProcesses [-Top 20] [-AsObject]
- Show-ShelliumPing -ComputerName HOST [-Count 4] [-AsObject] (1–10 запросов, ICMP, 1500 мс на запрос без учёта DNS)
- Show-ShelliumGitStatus [-Path PATH] -Trusted (только доверенный локальный репозиторий; не изменяет Git-настройки)

Set-ShelliumPresentationStyle -Style modern|minimal|mono [-NoAnimation] меняет режим текущей сессии. modern — цветные заголовки и индикаторы; minimal — компактные значения; mono — без принудительных цветов. NoAnimation отключает стадии Write-Progress. Не добавляем фиктивные задержки. Get-ShelliumPresentationStatus показывает активные обёртки и стиль. Привязки команд принадлежат отдельным динамическим модулям PowerShell; Disable-ShelliumPresentation снимает принадлежащие Shellium обёртки и сохраняет внешние изменения. При конфликте оставляет изменённую команду и предупреждает.

Tab сначала пытается принять подсказку PSReadLine, затем вызывает обычное автодополнение, если буфер не изменился. Ctrl+Spacebar открывает меню. Ctrl+A выделяет редактируемую строку, а не весь экран. Неизвестные пользовательские привязки сохраняются. Интерактивные клавиши необходимо проверить вручную.

Обновление установленной версии: собрать новый бинарник, проверить статус установки, выполнить Uninstall и Install в нужной редакции PowerShell, затем открыть новую сессию. Установка не меняет системный PATH, не включает CMD AutoRun, не отменяет политику выполнения. При конфликте профиля не применять принудительное удаление. CMD и Clink не получают PowerShell Presentation Engine; автоматическое выполнение чужого синтаксиса не реализовано. dir, ping и git не перехватываются автоматически. Стиль пока не сохраняется между сессиями.

**0.6.3:** the wrapper model above was replaced by interactive editor routing. See [Visual guide](VISUAL.md) for current behavior.
