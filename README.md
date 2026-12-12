# Zóny App

Desktopová aplikácia na spracovanie meraní pokrytia GSM, LTE a 5G. Rozhranie je napísané v Ruste pomocou GPUI Kit. Výber súborov a priečinkov zabezpečuje knižnica rfd.

## Používanie

V ľavom menu vyber sekciu a technológiu. Cesty môžeš zadať priamo alebo vybrať v dialógu. Po kliknutí na **Generovať** sa spracovanie spustí na pozadí. Správy a chyby sa zobrazia v spodnom paneli. Panel môžeš zbaliť alebo zmeniť jeho výšku potiahnutím horného okraja.

Ak sa pri zbalenom termináli vyskytne chyba, vedľa názvu **TERMINAL** sa zobrazí červený výkričník. Kliknutím naň otvoríš výpis. Nové generovanie predchádzajúci výpis vymaže.

- **Zóny** spracujú CSV merania GSM, LTE alebo 5G podľa mriežky 100 × 100 m. Pri výbere najlepšieho operátora môžeš pre LTE a 5G zadať minimálny SINR.
- **Body** spracujú viac súborov LTE alebo 5G. Pri NSA 5G pridaj pre každý bod dvojicu súborov LTE a 5G. Okrem CSV môžeš vytvoriť protokol zo šablóny XLSX.
- **Protokoly** vyplnia kópiu šablóny Excelu podľa vygenerovaných zón a parametrov merania. Pre varianty 5G a DB je dostupný výber NSA alebo SA.
- **Nastavenia** prepínajú svetlú a tmavú tému.

Aplikácia používa pôvodný súbor `%APPDATA%\App-zony-100m\config.json` na Windows a `$XDG_CONFIG_HOME/App-zony-100m/config.json` na Linuxe (štandardne v `~/.config`). Ukladá tému, stav terminálu, cesty a voľby zón aj výber stĺpcov 5G. Vstupy na stránkach bodov a protokolov sú dočasné.

Nastavenia z verzie Tauri sa načítajú priamo. Chýbajúce polia dostanú pôvodné predvolené hodnoty a neznáme položky sa pri zápise zachovajú. Aplikácia najprv zapíše dočasný súbor a až potom nahradí pôvodný. Ak sa existujúci súbor nepodarí načítať, aplikácia vypne ukladanie do ďalšieho spustenia a v termináli zobrazí chybu.

## Zostavenie na Windows

Potrebuješ rustup, Visual Studio Build Tools s podporou vývoja v C++ a Windows SDK. Rustup vyberie verziu Rustu podľa `rust-toolchain.toml`. Prvé zostavenie potrebuje prístup na internet kvôli závislostiam.

```powershell
cargo run --locked
cargo build --release --locked
```

Produkčná aplikácia je v `target\release\zony-app.exe`. Na spustenie stačí tento súbor. Vývojová verzia pri spustení zobrazí aj konzolu.

Profil `release` používa úroveň optimalizácie 3, jednu jednotku generovania kódu a plnú optimalizáciu pri linkovaní (LTO). Zostavenie preto trvá dlhšie a potrebuje viac pamäte. Vygenerovaný program používa štandardnú sadu inštrukcií cieľovej platformy, aby fungoval aj na iných počítačoch.

## Štruktúra

- `src/main.rs` otvára okno a inicializuje GPUI.
- `src/ui/` obsahuje navigáciu, formuláre, farby, terminál a stav aplikácie.
- `src/jobs.rs` kontroluje vstupy a volá funkcie spracovania pre vybranú stránku.

### Moduly v `src/`

| Modul | Úloha |
|---|---|
| `measurements/records/` | Štruktúry CSV, validácia a priemerovanie pre GSM, LTE a 5G |
| `measurements/csv_io.rs` a `filters.rs` | Načítanie dát a pravidlá operátorov |
| `measurements/zones.rs` | Priradenie meraní k mriežke a výber operátorov |
| `measurements/points/` | Stredy bodov, výber meraní a export vrátane NSA |
| `measurements/protocols/` | Výpočty pokrytia pre štandardný a DB protokol |
| `excel/` | Bunky, tabuľky a zápis meracích bodov do šablón |
| `utm/` | Prevod medzi zemepisnými súradnicami a UTM v oboch smeroch |
| `settings.rs` | Načítanie a ukladanie nastavení |
| `errors.rs` | Slovenské hlásenia pri práci so súbormi, CSV a XLSX |

## Licencia

Projekt používa [licenciu MIT](LICENSE). Prepočty UTM v `src/utm.rs` vychádzajú z knižnice [utm](https://github.com/gadomski/utm) pod licenciou MIT. Copyright (c) 2015 Peter J. Gadomski.
