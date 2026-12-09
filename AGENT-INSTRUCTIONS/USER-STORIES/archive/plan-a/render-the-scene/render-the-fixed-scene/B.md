# Render the fixed scene - detailed check

The command prints the picture as long plain-text image data. The tool may shorten very long output;
judge the lines you can see and say in your report when the output was cut short.

## Step 1

Run the command `cargo run --release`.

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

Look at several pixel lines further into the output.

Expected: they are still three whole numbers between 0 and 255 per line, with no text in between, so
the image continues cleanly rather than stopping or mixing in other output.

## Step 6

Check how the command ended.

Expected: exit code 0. The picture is the only output the program itself writes; nothing reports an
error.
