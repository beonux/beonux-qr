# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Made by `qrc --print`: change src/program/options.rs and run `make generated`.
$qrcOptions = [ordered]@{
    '--format' = @{ What = 'Default: terminal on a terminal, else svg'; Offers = @('svg', 'png', 'pdf', 'eps', 'terminal') }
    '--size' = @{ What = 'Width of an SVG or a PNG, default 512'; Offers = @('256', '512', '1024', '2048') }
    '--width' = @{ What = 'Width of a PDF or an EPS, default 50'; Offers = @('20', '30', '50', '100') }
    '--level' = @{ What = 'How much may be damaged, default M'; Offers = @('L', 'M', 'Q', 'H') }
    '--strongest' = @{ What = 'A higher level if the code stays as small'; Offers = @() }
    '--least-version' = @{ What = 'No smaller code than this, 1 to 40'; Offers = @('1', '2', '5', '10') }
    '--micro' = @{ What = 'A Micro QR code, for up to 35 digits'; Offers = @() }
    '--kanji' = @{ What = 'Write Japanese in about half the room'; Offers = @() }
    '--shape' = @{ What = 'The small squares'; Offers = @('square', 'rounded', 'circle', 'diamond') }
    '--eyes' = @{ What = 'The three large squares'; Offers = @('square', 'rounded') }
    '--ink' = @{ What = 'The dark colour, such as #1d1d1f'; Offers = @('#000000', '#1d1d1f', '#3e429a') }
    '--paper' = @{ What = 'The light colour, or none to see through'; Offers = @('none', '#ffffff', '#f3f3ff') }
    '--palette' = @{ What = 'Colours of Beonux or macOS'; Offers = @('black', 'beonux-dusk', 'beonux-porcelain', 'beonux-blue', 'beonux-indigo', 'beonux-slate', 'beonux-rose', 'beonux-coral', 'beonux-gilt', 'beonux-green', 'beonux-graphite', 'macos-blue', 'macos-purple', 'macos-pink', 'macos-red', 'macos-orange', 'macos-yellow', 'macos-green', 'macos-mint', 'macos-teal', 'macos-cyan', 'macos-indigo', 'macos-brown', 'macos-gray') }
    '--logo' = @{ What = 'A PNG or JPEG for the middle'; Offers = @() }
    '--outline' = @{ What = 'The figure that the code becomes'; Offers = @('none', 'circle', 'heart', 'hexagon', 'shield', 'bubble', 'beonux') }
    '--caption' = @{ What = 'A line below, such as "Scan to play"'; Offers = @() }
    '--title' = @{ What = 'What a screen reader says'; Offers = @() }
    '--print' = @{ What = 'Completions or the manual, and no code'; Offers = @('bash', 'zsh', 'fish', 'powershell', 'manual') }
    '-h' = @{ What = 'Show the options'; Offers = @() }
    '--help' = @{ What = 'Show the options'; Offers = @() }
    '--version' = @{ What = 'Show the version'; Offers = @() }
}
Register-ArgumentCompleter -Native -CommandName qrc -ScriptBlock {
    param($word, $line, $cursor)
    $before = @($line.CommandElements | Where-Object { $_.Extent.EndOffset -lt $cursor })
    $option = $qrcOptions[$before[-1].Extent.Text]
    $offers = if ($option.Offers) { $option.Offers } else { $qrcOptions.Keys }
    $offers | Where-Object { $_ -like ($word + '*') } | ForEach-Object {
        $what = if ($qrcOptions[$_]) { $qrcOptions[$_].What } else { $_ }
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $what)
    }
}
