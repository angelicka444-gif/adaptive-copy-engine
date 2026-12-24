
# Архитектура ACE — начальный прототип

Реализованы переносимые C++17 модули:
- StrategyPlanner — выбирает объяснимую ограниченную стратегию по переданным характеристикам устройств, топологии, workload и памяти.
- ScanWorkload — обходит дерево каталогов и формирует WorkloadSummary для планировщика. WorkloadAccumulator выполняет проверяемое накопление счётчиков и байтов с защитой от переполнения.

## Scanner: текущий контракт

- Считает только обычные файлы; каталоги и специальные объекты не входят в workload.
- Порог small включительный (size <= small_file_threshold_bytes), large включительный (size >= large_file_threshold_bytes). Пороги должны быть строго упорядочены; иначе scan возвращает issue.
- recursive=false ограничивает обход верхним уровнем.
- Ошибки перечисления, чтения статуса и размера сохраняются в ScanResult.issues; результат помечается complete=false, успешные соседние записи учитываются.
- При арифметическом переполнении накопление останавливается без изменения предыдущей сводки; arithmetic_overflow=true.
- Символические ссылки не обходятся. В Windows предусмотрена проверка FILE_ATTRIBUTE_REPARSE_POINT, чтобы пропускать также junction и другие reparse points. Этот Win32 путь пока не собран и не испытан на Windows.
- Scan не является snapshot: дерево может измениться во время обхода. Удалённый/переименованный файл может дать issue. Сканирование не меняет исходные данные.

## Границы и следующие слои

Scanner пока синхронный и агрегирующий: он не сохраняет per-file manifest, не предоставляет отмену/прогресс, не вычисляет хэши и не гарантирует согласованный snapshot. Ошибки доступа/исчезновения должны быть проверены на Windows; текущий детерминированный тест использует отсутствующий корень, а не ACL-denied объект.

Platform discovery, copy engine, telemetry/adaptation, Explorer integration, UI и installer пока не реализованы. Очередь и бюджет буферов — верхние границы планирования, а не требование постоянно занимать все слоты. Предположения о пользе стратегий требуют физических тестов.



## Глобальные клавиатурные сочетания Windows

Горячие клавиши ACE — opt-in функция на базе документированного Win32 RegisterHotKey и WM_HOTKEY, с привязкой к окну приложения и обязательным UnregisterHotKey. Никаких WH_KEYBOARD_LL hooks, DLL injection или внедрения в Explorer/другие процессы.

Две независимые настройки:
- Перехват Ctrl+C/Ctrl+V — выключен по умолчанию. При включении ACE пытается зарегистрировать Ctrl+C и Ctrl+V; при выключении снимает обе регистрации.
- Пользовательские сочетания — включены по умолчанию: Alt+C копировать, Alt+V вставить. Пользователь может назначить другие поддерживаемые комбинации.

RegisterHotKey не гарантирует захват любой комбинации: Windows откажет при конфликте/резервировании. Ошибка должна быть видна пользователю, конфликтующее сочетание не должно молча считаться активным. Смена/выключение/закрытие окна обязаны освобождать регистрацию. Поведение Ctrl+C/V в других приложениях при включённой опции зависит от успешной регистрации Windows; универсальный low-level перехват не обещается.


## Global hotkeys (Windows GUI)

The GUI owns a dedicated hotkey thread. It registers enabled combinations with Win32 RegisterHotKey, consumes WM_HOTKEY messages, and unregisters all successfully registered IDs on reconfiguration and shutdown. The GUI thread receives typed copy/paste events over an mpsc channel; it remains the only owner of the queue and executor state. Ctrl+C is handled only when the foreground window class identifies Explorer/Desktop; ACE forwards the standard Ctrl+C keystroke and reads the resulting CF_HDROP list. Paste reads CF_HDROP and invokes the existing queue/batch executor. Settings are persisted under %APPDATA%\\ACE\\settings.ini. No low-level keyboard hook, injected DLL, or duplicate copy engine is used. RegisterHotKey conflicts are surfaced to the user and cannot be forcibly overridden.
