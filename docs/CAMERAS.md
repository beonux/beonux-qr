<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Codes in front of a phone

Programs read every code of this library in the tests. A camera is another matter: light, paper, glass and a moving hand. This page says what a phone made of each code on one sheet.

**An iPhone with its own camera app read 26 of the 27 codes, from a screen and from paper, on 2027-01-01.** It read no Micro QR code. That is one phone, one printer and one day: it is no promise for yours.

## The sheet

```sh
cargo run --example camera_sheet > sheet.html
```

Open `sheet.html` on a screen, and print it at 100 percent. Point the camera of the phone at one code after the other and tick what happened. The line at the end of the page goes into the table.

ZXing (zxing-cpp 3.2.3) read all 27 codes from pictures of the sheet on 2027-01-01. So a code that a phone refuses is right, and the phone does not know its kind or its shape.

## The results

| Code | What a scan should do | Screen | Paper |
| :--- | :--- | :--- | :--- |
| 1. Squares, 10 mm | Opens beonux.com | Yes | Yes |
| 2. Squares, 15 mm | Opens beonux.com | Yes | Yes |
| 3. Squares, 20 mm | Opens beonux.com | Yes | Yes |
| 4. Rounded | Opens beonux.com | Yes | Yes |
| 5. Circles | Opens beonux.com | Yes | Yes |
| 6. Diamonds | Opens beonux.com | Yes | Yes |
| 7. With a logo | Opens beonux.com | Yes | Yes |
| 8. Blue on white | Opens beonux.com | Yes | Yes |
| 9. Figure: circle | Opens beonux.com | Yes | Yes |
| 10. Figure: heart | Opens beonux.com | Yes | Yes |
| 11. Figure: hexagon | Opens beonux.com | Yes | Yes |
| 12. Figure: shield | Opens beonux.com | Yes | Yes |
| 13. Figure: bubble | Opens beonux.com | Yes | Yes |
| 14. Figure: beonux | Opens beonux.com | Yes, in the drawing below | Yes |
| 15. Contact | Offers to save Ada Example | Yes | Yes |
| 16. Wi-Fi | Offers to join "Example; upstairs", which does not exist | Yes | Yes |
| 17. Event | Offers an event on 1 June 2027 | Yes | Yes |
| 18. Text message | Offers a message with JOIN | Yes | Yes |
| 19. Call | Offers a call | Yes | Yes |
| 20. Letter | Offers a letter with the subject Hello | Yes | Yes |
| 21. Place | Shows a place in London | Yes | Yes |
| 22. SEPA transfer | A banking app fills in 12.30 euro; do not send it | Yes | Yes |
| 23. One-time password | An authenticator app adds Example; delete it afterwards | Yes | Yes |
| 24. Micro QR | Shows PART 7 | No | No |
| 25. Kanji | Shows 東京都 | Yes | Yes |
| 26. One of several | Shows a part, or asks for the rest | Yes | Yes |
| 27. One of several | Shows a part, or asks for the rest | Yes | Yes |

The figures (9 to 14) were drawn anew on the same day, after the screen and before the paper. Of the drawings as they are now the phone was shown the circle, the heart and the b on the screen. It read the hexagon, the shield and the bubble from the screen with lines that were a little softer, and from paper as they are.

## On paper

The sheet was printed on A4 with a Brother HL-L2400DW, a black and white laser printer, at 100 percent.

| Try | Read |
| :--- | :--- |
| The sheet, one code after the other | 18 of 27. Not read: 1, 3, 4, 6, 11, 12, 13, 17, 24 |
| The same nine again | none |
| The nine on a new page, further apart | 6 of 9. Not read: 12, 13, 24 |
| Shield and bubble with four others, each after the camera app was closed and opened | all but the Micro QR code, which was not on that page |

**An iPhone shows no link for an address that it has just shown.** Fourteen codes of the sheet had the same address, and so a code that was read looked like one that was not. The yellow frame around the code was there, and the link was not. Since then each code on the sheet has an address of its own, and the codes stand further apart. If you try codes on a phone, do the same.

## The b of Beonux

The b of 0.0.9 had eyes that were round outside, and the iPhone did not read it. Several drawings were compared on the screen. The first rounds had one address on every code, so their numbers say nothing for certain, and they led to a wrong belief: that the hole was too large. This is the round that counts, with a different address on every code, up to 8 seconds each, in mixed order:

| The b | Share of the hole | Read | Seconds until somebody pressed a key |
| :--- | ---: | ---: | :--- |
| As in 0.0.9: round eyes, thin round lines | 39% | 0 of 3 | |
| Round eyes, lines a module wide | 39% | 1 of 3 | 1.7 |
| Eyes with outer corners, lines half as round | 39% | 3 of 3 | 1.1, 1.9, 1.0 |
| The same with fully round lines | 39% | 4 of 5 | 1.7, 1.2, 1.0, 0.9 |
| **Eyes with outer corners, lines half as round, bolder strokes** | 27% | 3 of 3 | 2.1, 1.1, 2.1 |
| A plain code beside them | none | 1 of 1 | 1.8 |

So for this phone the corners of the eyes decide, and the size of the hole does not. `rqrr`, a strict reader, shows the same: it read no figure while the eyes were round outside, and reads all of them since. The one with fully round lines comes from a round of its own.

The b is the last one in the table, in bold. With a shadow across the code, `rqrr` read it 6 of 6 times, and the one with the larger hole 0 of 6. It also holds more text.

What this does not show: another phone, a long text, or colours. Three of three is not a promise.

Pictures made on a computer foretold none of it. Of 72 that were turned, tilted, small, blurred and noisy, Apple Vision read 57 of a b that the phone did not read. They are no proof for a phone.
