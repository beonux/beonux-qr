<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Codes in front of a phone

Programs read every code of this library in the tests. A camera is another matter: light, paper, glass and a moving hand. This page says what a phone made of each code on one sheet.

**No phone has read the sheet yet.** An empty cell was not tried.

## The sheet

```sh
cargo run --example camera_sheet > sheet.html
```

Open `sheet.html` on a screen, and print it at 100 percent. Point the camera of the phone at one code after the other and tick what happened. The line at the end of the page goes into the table.

ZXing (zxing-cpp 3.2.3) read all 27 codes from pictures of the sheet on 2027-01-01. So a code that a phone refuses is right, and the phone does not know its kind or its shape.

## The results

| Code | What a scan should do | Screen | Paper |
| :--- | :--- | :--- | :--- |
| 1. Squares, 10 mm | Opens beonux.com | | |
| 2. Squares, 15 mm | Opens beonux.com | | |
| 3. Squares, 20 mm | Opens beonux.com | | |
| 4. Rounded | Opens beonux.com | | |
| 5. Circles | Opens beonux.com | | |
| 6. Diamonds | Opens beonux.com | | |
| 7. With a logo | Opens beonux.com | | |
| 8. Blue on white | Opens beonux.com | | |
| 9. Figure: circle | Opens beonux.com | | |
| 10. Figure: heart | Opens beonux.com | | |
| 11. Figure: hexagon | Opens beonux.com | | |
| 12. Figure: shield | Opens beonux.com | | |
| 13. Figure: bubble | Opens beonux.com | | |
| 14. Figure: beonux | Opens beonux.com | | |
| 15. Contact | Offers to save Ada Example | | |
| 16. Wi-Fi | Offers to join "Example; upstairs", which does not exist | | |
| 17. Event | Offers an event on 1 June 2027 | | |
| 18. Text message | Offers a message with JOIN | | |
| 19. Call | Offers a call | | |
| 20. Letter | Offers a letter with the subject Hello | | |
| 21. Place | Shows a place in London | | |
| 22. SEPA transfer | A banking app fills in 12.30 euro; do not send it | | |
| 23. One-time password | An authenticator app adds Example; delete it afterwards | | |
| 24. Micro QR | Shows PART 7 | | |
| 25. Kanji | Shows 東京都 | | |
| 26. One of several | Shows a part, or asks for the rest | | |
| 27. One of several | Shows a part, or asks for the rest | | |
