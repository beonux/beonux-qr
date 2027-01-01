<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Codes in front of a phone

Programs read every code of this library in the tests. A camera is another matter: light, paper, glass and a moving hand. This page says what a phone made of each code on one sheet.

**An iPhone with its own camera app read 25 of the 27 codes from a screen on 2027-01-01.** It read no Micro QR, and not the b of Beonux. The b was then drawn anew, and the same phone read it 4 of 4 times. Nothing was tried on paper yet: an empty cell was not tried.

## The sheet

```sh
cargo run --example camera_sheet > sheet.html
```

Open `sheet.html` on a screen, and print it at 100 percent. Point the camera of the phone at one code after the other and tick what happened. The line at the end of the page goes into the table.

ZXing (zxing-cpp 3.2.3) read all 27 codes from pictures of the sheet on 2027-01-01. So a code that a phone refuses is right, and the phone does not know its kind or its shape.

## The results

| Code | What a scan should do | Screen | Paper |
| :--- | :--- | :--- | :--- |
| 1. Squares, 10 mm | Opens beonux.com | Yes | |
| 2. Squares, 15 mm | Opens beonux.com | Yes | |
| 3. Squares, 20 mm | Opens beonux.com | Yes | |
| 4. Rounded | Opens beonux.com | Yes | |
| 5. Circles | Opens beonux.com | Yes | |
| 6. Diamonds | Opens beonux.com | Yes | |
| 7. With a logo | Opens beonux.com | Yes | |
| 8. Blue on white | Opens beonux.com | Yes | |
| 9. Figure: circle | Opens beonux.com | Yes | |
| 10. Figure: heart | Opens beonux.com | Yes | |
| 11. Figure: hexagon | Opens beonux.com | Yes | |
| 12. Figure: shield | Opens beonux.com | Yes | |
| 13. Figure: bubble | Opens beonux.com | Yes | |
| 14. Figure: beonux | Opens beonux.com | No; the new drawing: yes | |
| 15. Contact | Offers to save Ada Example | Yes | |
| 16. Wi-Fi | Offers to join "Example; upstairs", which does not exist | Yes | |
| 17. Event | Offers an event on 1 June 2027 | Yes | |
| 18. Text message | Offers a message with JOIN | Yes | |
| 19. Call | Offers a call | Yes | |
| 20. Letter | Offers a letter with the subject Hello | Yes | |
| 21. Place | Shows a place in London | Yes | |
| 22. SEPA transfer | A banking app fills in 12.30 euro; do not send it | Yes | |
| 23. One-time password | An authenticator app adds Example; delete it afterwards | Yes | |
| 24. Micro QR | Shows PART 7 | No | |
| 25. Kanji | Shows 東京都 | Yes | |
| 26. One of several | Shows a part, or asks for the rest | Yes | |
| 27. One of several | Shows a part, or asks for the rest | Yes | |

The figures (9 to 14) have been drawn anew since. Of the new drawings the phone was shown the circle and the heart, twice each, and read them every time. The new hexagon, shield and bubble were not in front of it.

## The b of Beonux

Why did the phone not read the b? All answers are from the same iPhone, its own camera app and a screen, on 2027-01-01. Each code stood alone, and a code that gave no link within a few seconds counts as not read.

**The corners of the eyes.** With eyes that were round outside, the b was read 0 of 7 times. With outer corners that are there, and round only inside, it was 5 of 7, and 3 of 7 when the lines were less round as well. `rqrr`, a strict reader, showed the same: it read no figure before, and reads all of them since.

**The size of the hole.** Then three codes were compared, each 60 mm wide with its border and up to 8 seconds on the screen:

| Code | Share of the hole | Read | Seconds until somebody pressed a key |
| :--- | ---: | ---: | :--- |
| Plain, version 5 | none | 4 of 4 | 5.2, 1.6, 1.4, 1.0 |
| The same with a hole, without a letter | 39% | 2 of 4 | 2.2, 2.6 |
| The b with that hole | 39% | 2 of 4 | 6.8, 7.9 |

So it was the hole and not the letter. Three drawings with a smaller hole followed:

| The b | Share of the hole | Read | Seconds |
| :--- | ---: | ---: | :--- |
| Version 3, strokes of 8 modules | 20% | 4 of 4 | 4.3, 1.3, 1.7, 1.3 |
| **Version 4, strokes of 8 modules** | 27% | 4 of 4 | 2.2, 1.7, 1.2, 1.4 |
| Version 5, strokes of 10 modules | 21% | 4 of 4 | 2.3, 2.1, 2.0, 1.2 |

The b is the second one: its strokes come nearest to those of the mark.

What this does not show: one phone, one text, black on white, from a screen. Four of four is not a promise.

Pictures made on a computer did not foretell any of this. Of 72 that were turned, tilted, small, blurred and noisy, Apple Vision read 49 of the b as it is now, and 57 of one that the phone did not read at all. They are no proof for a phone.

Where every scan counts, take a code without a figure.
