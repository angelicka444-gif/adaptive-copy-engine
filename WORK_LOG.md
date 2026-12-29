## 2026-12-29 — queue diagnostics, progress, recovery and storage validation

- File outcome records теперь сохраняют `io::ErrorKind`; GUI переводит типичные конфликты и filesystem failures в понятные объяснения и сохраняет исходное сообщение ОС.
- Очередь и журнал результатов переключены на egui row virtualization; GUI stress fixture расширен до 5 000 элементов в каждой коллекции, полные строки доступны через hover.
- Executor telemetry отдельно считает успешные, неуспешные и завершённые исходы. Отменённые задания не продвигают общий прогресс; GUI сливает монотонные счётчики без отката из-за гонок уведомлений.
- Штатное завершение и channel disconnect используют общую очистку; panic/disconnect очищает текущий файл, активные worker и queued-task state. Добавлен simulated-panic regression test.
- Storage classification теперь требует SATA bus для присвоения SATA SSD. Добавлены тесты bus classification HDD/NVMe/removable, aggregation source roots, planner matrix и противоречивых меток одного диска.
- Добавлен benchmark без дополнительных crates: чередует adaptive и conservative single-queue прогоны на одинаковых физических путях, проверяет snapshot дерева копии и записывает CSV. Физические измерения не выполнены; ускорение не заявляется.
