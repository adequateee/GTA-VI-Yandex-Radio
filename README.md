# GTA VI Kitsune Radio (Yandex Music Rusted / SMTC Fork)

Форк [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio), адаптированный под **[Яндекс Музыка Rusted · Kitsune Edition](https://github.com/adequateee/yamusic_rusted)** и любой другой медиаплеер Windows с поддержкой SMTC.

Станция **«Kitsune Radio»** появляется прямо на колесе радио в GTA VI (сборка Xbox `1.0.2.1` под `larp` / `VISE` / `ViceASI`): звук идёт через игровой аудиодвижок машины, громкость выравнивается к `-14 LUFS`, название и все исполнители выводятся на колесо, а танец в машине подстраивается под темп трека.

## Отличия от оригинального мода

- По умолчанию настроен на **`yamusic_rusted.exe`** (`AUMID = "YandexMusic.Rusted"`), название станции — **`Kitsune Radio`**, встроенная иконка — логотип `yamusic_rusted` (`256×256`).
- **Гибкий `vi_radio.toml`** (см. `vi_radio.toml.example`): можно без пересборки сменить `station_name`, `process_name`, `aumid`, свою иконку (`icon = "..."` или `icon.png` рядом с `.asi`) и включить транслитерацию кириллицы (`transliterate = true`).
- Для сторонних SMTC-плееров отключены Spotify-специфичные проверки (UI Automation окна Spotify и `local-files.bnk`), а живая нормализация громкости к `-14 LUFS` работает сразу с первой секунды трека (с кэшированием в `vi_radio_loudness.txt`).
- `auto_update` отключён по умолчанию, чтобы релизы оригинального Spotify-мода не перезаписали форк.

## Установка

1. Закройте игру.
2. Скопируйте собранный `vi_radio.asi` в папку модов вашего рантайма:
   - **larp:** `Larp\mods\`
   - **VISE / ViceASI:** `plugins\` или `scripts\`
3. (Опционально) Скопируйте `vi_radio.toml.example` рядом с `vi_radio.asi` под именем `vi_radio.toml` и отредактируйте параметры (например, `album_art = true` для обложек треков или `transliterate = true`, если шрифт игры не отображает кириллицу).
4. Запустите `yamusic_rusted.exe` и GTA VI, сядьте в машину и выберите **Kitsune Radio** на колесе радио.
   - Держите ползунок громкости внутри `yamusic_rusted` на **100%** (мод сам приглушает вывод на рабочий стол на `-80 дБ`, пока играет станция, и возвращает громкость обратно после выхода).

## Сборка из исходников

```powershell
cd asi
cargo test --lib
cargo build --release
Copy-Item -Force target\release\vi_radio.dll ..\vi_radio.asi
```

## Благодарности и лицензия

Основано на [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) ([MIT](LICENSE)), [VI-Patch](https://github.com/ZiZc3/VI-Patch) и [larp](https://github.com/larpcity/larp). Не содержит игровых файлов и не связано с Rockstar Games, Take-Two Interactive, Яндексом или ВКонтакте.
