# Icons

`MaterialSymbolsOutlined.ttf` is Google's Material Symbols Outlined icon font
(https://fonts.google.com/icons), Apache-2.0. It is carried inside the program
so every icon draws the same on any machine.

The copy here is cut down to the icons the program uses, so it stays small.
To add an icon: take the name from the Material Symbols site, find its codepoint
in Google's `material-design-icons` variablefont `.codepoints` file, subset the
font to include it, and add the name and codepoint to the `ICONS` table in
`src/icons.rs`.
