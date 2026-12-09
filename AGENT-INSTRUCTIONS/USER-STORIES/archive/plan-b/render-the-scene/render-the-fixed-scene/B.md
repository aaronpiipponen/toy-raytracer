# Render the fixed scene - detailed check

The command prints the picture as long plain-text image data. The tool may shorten very long output;
judge the lines you can see and say in your report when the output was cut short.

## Step 1

Run the command `~/.cargo/bin/cargo run --release`.

Expected: it finishes with exit code 0. Any build messages the command prints come before the image
data.

## Step 2

Find where the image data starts, after the build messages if they appear.

Expected: the first image line is `P3`, the next is `200 100`, and the next is `255`. That declares a
plain-text image 200 pixels wide, 100 pixels high, with colour values up to 255.

## Step 3

Look at the pixel lines after the header. Each one describes one pixel as three whole numbers.

Expected: every visible pixel line holds exactly three whole numbers, each between 0 and 255. There
are no blank lines, messages or other text among the pixel lines.

## Step 4

Look at the very first pixel line, the top-left corner of the picture.

Expected: the third number is larger than the first, because the top of the picture is blue sky
rather than ground.

## Step 5

Run the command `~/.cargo/bin/cargo run --release | awk 'NR == 2 { width = $1; height = $2 } NR > 3 { row = int((NR - 4) / width); if ($1 == 127 && $2 == 91 && $3 == 250) { count[row]++; col = (NR - 4) % width; if (!(row in first) || col < first[row]) first[row] = col; if (!(row in last) || col > last[row]) last[row] = col } } END { for (row = 0; row < height; row++) if (count[row] > 0) { print "row", row ":", count[row], "columns", first[row], "to", last[row]; total += count[row] } print "total:", total }'`.

Expected: it prints one line for each picture row that holds triangle pixels, in the form `row <number>: <count> columns <first> to <last>`, then a `total:` line. The rows run from 21 to 49, so the block sits in the upper half. The count starts at 1 on row 21 and grows to 25 on row 49, and the columns spread from 149 to the range 130 to 154, so the block widens downward from a point into an upright triangle. The `total:` line reads `362`. The output is short and is not truncated.

## Step 6

Check how the image command from Step 1 ended.

Expected: exit code 0. The picture is the only output the program itself writes; nothing reports an error.
