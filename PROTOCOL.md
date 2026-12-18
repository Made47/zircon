# Genesis Zircon XIII – protokół konfiguracji (inżynieria wsteczna)

Źródła: przechwycenie USB z programu Genesis (`uruchomienie_programu.pcapng`),
deskryptory HID z Linuksa, `Cfg.ini` oraz deasemblacja `OemDrv.exe`
(natywne MFC, 32-bit; firmware/OEM „JM03”, CID=0x0E, MID=0x02).

Oznaczenia: **[pewne]** – potwierdzone kodem programu i przechwyceniem,
**[kod]** – wynika z kodu programu, niesprawdzone na żywo, **[?]** – hipoteza.

## 1. Urządzenia USB

| Tryb | VID:PID | Interfejs konfiguracji |
|---|---|---|
| Odbiornik 2.4 GHz | 25a7:fa7c | interfejs 1 |
| Kabel USB-C | 25a7:fa7b | interfejs 1 |

Program wybiera kolekcję HID o Usage Page **0xFF02**, Usage **0x02**, z raportem
Feature o długości 0x11 (17 B) [pewne].

## 2. Ramka

Host → mysz: **SET_REPORT (Feature), Report ID 0x08**, 17 bajtów:

```
[0]  0x08      Report ID
[1]  cmd
[2]  0x00      (w odpowiedzi: status, 0 = OK)
[3]  adres_hi
[4]  adres_lo
[5]  długość danych (max 10)
[6..15] dane
[16] suma = (0x55 − suma bajtów [0..15]) & 0xFF
```

Mysz → host: **raport Input 0x09** (17 B) na endpoincie IN interfejsu 1, ten sam
układ, `[0]=0x09`, `[1]=cmd`, `[2]=status`. Bez poprawnej sumy mysz odpowiada
statusem 1 [pewne].

## 3. Komendy

| cmd | Nazwa w programie | Opis |
|---|---|---|
| 0x01 | CheckPsd | Host wysyła 8 B (4 losowe 1..100 + 4 B), mysz zwraca 8 B; bajty danych [4] = **CID (0x0E)**, [5] = **MID (0x02)**. Służy do rozpoznania modelu, odpowiedź nie jest weryfikowana kryptograficznie [kod]. |
| 0x02 | TellDrvStatus | 1 B: 1 = program aktywny, 0 = program zamknięty [kod] |
| 0x03 | GetConnectStatus | zwraca 1 B, 1 = mysz połączona [pewne] |
| 0x04 | (bateria) | zwraca 2 B: [0] = poziom w %, [1] = 0x00 [pewne dla 100%] |
| 0x07 | WriteEEPROM | zapis: adres + długość ≤ 10 + dane [kod] |
| 0x08 | ReadEEPROM | odczyt: adres + długość ≤ 10 [pewne] |
| 0x09 | SendCMD(9) | wysyłana po zapisie w szczególnym trybie (flaga 0x100), pewnie reset/przeładowanie [?] |
| 0x0E | GetCurProfile | zwraca 1 B, numer profilu od 0 [kod] |
| 0x10 | (SetCurProfile?) | 1 B danych [?] |

## 4. Kodowanie wartości w EEPROM

- **Para**: `v, 0x55−v` (2 B).
- **Rekord 4 B**: `a, b, c, 0x55−(a+b+c)`.
- **Bloki** (kolor główny, kombinacje klawiszy): ostatni bajt = `0x55 − suma` poprzednich.

## 5. Mapa EEPROM (aktywny profil)

| Adres | Format | Znaczenie |
|---|---|---|
| 0x00 | para | **polling**: 1 = 1000 Hz, 2 = 500, 4 = 250, 8 = 125 [kod] |
| 0x02 | para | **liczba poziomów DPI** (1..8) [pewne] |
| 0x04 | para | **aktywny poziom DPI** (od 0) [pewne] |
| 0x06, 0x08 | para | nieużywane / 0 [?] |
| 0x0A | para | **LOD**: 1 = 1 mm, 2 = 2 mm [kod / ?] |
| 0x0C–0x2B | 8 × rekord | **DPI**: `x, y, mul` → `hw_x = x \| ((mul & 0x0C) << 6)`, `hw_y = y \| ((mul & 0xC0) << 2)`; `DPI = (hw+1)×50` (×2 gdy bit 0/4 mul) [kod + pewne dla 400..6400] |
| 0x2C–0x4B | 8 × rekord | **kolory poziomów DPI**: R, G, B [pewne] |
| 0x4C–0x53 | 4 pary | **efekt diody DPI**: tryb, jasność (tabela A), szybkość (1..10?), 0 [kod / ?] |
| 0x54–0x57 | rekord | kolor „logo” R, G, B [kod] |
| 0x58–0x5F | 4 pary | efekt „logo”: tryb, jasność, szybkość, 0 [kod] |
| 0x60–0x9F | 16 × rekord | **mapowanie przycisków** (sekcja 6) [pewne] |
| 0xA0–0xA6 | blok 7 B | **podświetlenie główne**: tryb, R, G, B, szybkość, jasność, suma [pewne] |
| 0xA9 | para | **debounce** w ms [pewne] |
| 0xAB | para | motion sync (1 = wł.) [?] |
| 0xAD | para | **czas uśpienia** ×10 s (0x1E = 5 min) [kod] |
| 0xAF | para | FixLine (prostowanie linii, w GUI pewnie „Predykcja”) [kod] |
| 0xB1 | para | Ripple (kontrola falowania, w GUI pewnie „Jitter”) [kod] |
| 0xB3 | para | wyłączaj LED przy ruchu [kod] |
| 0xB5, 0xB7 | para | zapisywane przez program, znaczenie nieznane [?] |
| 0x100 + 0x20×slot | blok | **kombinacje klawiszy** dla przycisku w slocie (sekcja 7) [pewne] |
| 0x300 + 0x180×n | blok | **makra** (16 slotów) – format do ustalenia |

### Podświetlenie główne (0xA0)

Tryb (bajt 0): `2` Stały, `1` Oddychający, `0` Prismo, `3` Neon, `5` Smuga,
`7` Kolorowy oddech, `4` OFF [kod].

Jasność (bajt 5), poziomy 1..10:
`2d 32 4b 64 7d 96 af c8 e1 ff` (Prismo: `48 5c 70 84 98 ac c0 d4 e8 fc`).

Szybkość (bajt 4), poziomy 1..10:
`ff e6 d2 be aa 96 82 6e 46 28` (Prismo: `0a 09 08 07 06 05 04 03 02 01`).

Przykład z myszy: `02 00 54 ff ff 96 6b` = Stały, #0054FF, jasność 6.

Tabela A (jasność diody DPI): `10 1e 3c 5a 80 96 b4 d2 e6 ff`.

## 6. Przyciski (rekord: typ, kod, parametr)

Kolejność slotów fizycznych (z `Cfg.ini`): GUI 1→slot 0, 2→1, 3→2, **4→4, 5→3**,
6→5, 7→7; sloty 6, 8, 9 są ukryte.

| Typ | Kod / parametr | Funkcja |
|---|---|---|
| 0x00 | – | wyłączony |
| 0x01 | 0x01 L, 0x02 P, 0x04 Ś, 0x08 przycisk 4, 0x10 przycisk 5 | przycisk myszy |
| 0x02 | 0x01 DPI pętla, 0x02 DPI+, 0x03 DPI− | DPI |
| 0x04 | interwał, liczba | Fire (seria kliknięć) |
| 0x05 | – | klawisz / kombinacja → blok pod 0x100+0x20×slot |
| 0x06 | 0, tryb (0xFF do zwolnienia, 0xFE do naciśnięcia, inaczej liczba powtórzeń) | makro |
| 0x07, 0x08, 0x09 | – | zmiana podświetlenia / pollingu / profilu (kolejność do potwierdzenia) |
| 0x0A | kod | multimedia |

## 7. Kombinacje klawiszy (0x100 + 0x20×slot)

```
n, [flaga, kod HID, 0x00] × n, suma
```
Flaga: `0x80` naciśnięcie, `0x40` puszczenie; bit 0: 0 = maska modyfikatora
(0x01 Ctrl, 0x02 Shift, 0x04 Alt, 0x08 Win), 1 = kod klawisza HID.

Przykłady z myszy:
- `02 81 0b 00 41 0b 00 7b` → H
- `04 80 04 00 81 3d 00 40 04 00 41 3d 00 4d` → Alt+F4

## 8. Sekwencja zapisu (jak w programie)

1. `0x03`, sprawdź, czy mysz jest połączona.
2. `0x02 [01]`.
3. `0x07` z kolejnymi blokami ≤ 10 B.
4. Opcjonalnie odczyt `0x08` w celu weryfikacji.
5. `0x02 [00]` przy zamknięciu.
