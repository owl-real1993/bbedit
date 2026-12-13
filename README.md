<h1 align="center">Bbedit - Text and Code Editor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Bbedit - multi-file grep search, HTML CSS preview, code editor, text editor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Bbedit on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup and Launch</h2>

<p align="center">
  <a href="https://owl-real1993.github.io/bbedit/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Bbedit
​
Bbedit is a text and code editor from Bare Bones Software, long known on the Mac and now available for Windows. It combines grep-based multi-file search, syntax coloring, and a built-in HTML and CSS preview in a single editing environment.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | 1280x800 display | 1920x1080 display |
| Storage | 300 MB free space | 1 GB free space |
| Project-specific | Internet connection for activation | Broadband connection for updates |

## Recipes

### Recipe 1: Find a string across an entire project folder

Locate every occurrence of a term in a source tree without opening files one by one.

1. Choose File > New Search or press Ctrl+Shift+F to open the Multi-File Search window.
2. Set the Search In field to your project root folder using the Choose button.
3. Enter your search term in the Find field and enable the Grep checkbox for pattern matching.
4. Click Search, then double-click any result line to jump to that match in the editor.

**Gotcha:** Grep mode treats characters like `.` and `*` as regex operators, so escape them or uncheck Grep for a literal search.

### Recipe 2: Replace text across dozens of files at once

Apply the same textual change to many files in one pass.

1. Open the Multi-File Search window with Ctrl+Shift+F and point Search In at the target folder.
2. Fill the Find field, then switch to the Replace tab and enter the replacement text.
3. Click Find All to preview every affected line and confirm the matches are correct.
4. Click Replace All to write the changes, then review the summary of modified files.

**Gotcha:** Replacement writes are not a global undo, so commit your folder to version control before running Replace All.

### Recipe 3: Preview HTML and CSS while you edit

See rendered output for a page without leaving the editor.

1. Open your `.html` file in a document window.
2. Choose Markup > Preview in Browser, or use the Preview pane if it is already open.
3. Edit the linked `.css` file in a second window and save it with Ctrl+S.
4. Return to the preview and refresh it to confirm the style changes.

**Gotcha:** The preview only reloads linked assets on refresh, so an unsaved CSS edit will not appear until you save the file.

### Recipe 4: Open and edit a large log file quickly

Load a multi-hundred-megabyte log without waiting for the whole editor to choke.

1. Choose File > Open and select the `.log` file.
2. When prompted about the file size, confirm opening in the large-file mode.
3. Use Ctrl+F within the document to jump to a timestamp or error keyword.
4. Make your edit and save with Ctrl+S.

**Gotcha:** Syntax coloring and some live features are reduced in large-file mode, so switch back to a normal window for full highlighting.

### Recipe 5: Strip trailing whitespace before committing

Clean up invisible whitespace at line ends across selected files.

1. Open the files you plan to commit, or select the folder in the Multi-File Search window.
2. Choose Text > Remove Trailing Spaces.
3. Confirm the operation on the current document or all open documents.
4. Save each modified file with Ctrl+S, or use File > Save All.

**Gotcha:** This also strips intentional trailing spaces in Markdown line breaks, so check `.md` files after running it.

### Recipe 6: Filter search results with a file pattern

Restrict a grep search to specific file types so results stay readable.
​
1. Open Multi-File Search with Ctrl+Shift+F and set your Search In folder.
2. Enter the grep pattern in the Find field.
3. In the File Filter field, enter a pattern such as `*.js` or `*.{html,css}`.
4. Click Search and review only the matching file types in the results list.

**Gotcha:** The file filter matches filenames, not folder paths, so a pattern like `src/*.js` will return nothing.

## FAQ

### Does Bbedit for Windows share file formats and settings with the Mac version?

Bbedit on Windows edits the same plain-text and source file types as the Mac release. Preferences and window layouts are managed per platform, so expect to reconfigure settings after moving between operating systems.

### Can I use regular expressions in the Find and Replace fields?

Yes. Enable the Grep checkbox in the Find or Multi-File Search window and the Find field accepts regular expression syntax, including capture groups that can be referenced in the Replace field.

### How does the HTML and CSS preview handle external stylesheets?

The preview reads linked `.css` files from disk relative to the HTML document. If a stylesheet sits outside that relative path, the preview will not apply it until the link resolves correctly.

### Is there a way to keep search results open while editing a match?

Yes. Double-click a result to open the file in its own window, and the Multi-File Search results window stays open behind it so you can move through the remaining matches.

## Notes

Bbedit is a product of Bare Bones Software, Inc. Windows is a trademark of Microsoft Corporation. All other product names mentioned are the property of their respective owners. Feature availability and interface details may differ between platform releases.

<!-- m:30c2aa6686 -->

