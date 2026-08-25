# GitHub Dark Contrast delta theme

"github-dark-contrast" delta "feature"(/theme) that uses the `GitHub Dark Contrast.tmTheme`

```bash
delta ./example_code_a.rs ./example_code_b.rs --syntax-theme "GitHub Dark Contrast"
```

<div style="display: flex; justify-content: center;">
	<img src="Screenshot.png" height="600px" />
</div>

## How to install?

`GitHub Dark Contrast.tmTheme` needs to be installed as a bat theme from this repo: \
[github-dark-contrast-theme.tmTheme](https://github.com/Peanutt42/github-dark-contrast-theme.tmTheme)

After installing the syntax theme, you can add this delta "feature" snippet to your delta themes configuration in `~/.config/delta/themes.gitconfig`.

#### Either by adding this at the end of the file:

`themes.gitconfig`:
```gitconfig
[delta "github-dark-contrast"]
    #author: Peanutt42, see https://github.com/Peanutt42/github-dark-contrast-theme.nvim for neovim theme
    #mostly copied from mantis-shrimp
    dark = true
    side-by-side = false
    keep-plus-minus-markers = true
    hyperlinks = true
    file-added-label = [+]
    file-copied-label = [==]
    file-modified-label = [*]
    file-removed-label = [-]
    file-renamed-label = [->]
    file-style = omit
    zero-style = syntax
    syntax-theme = GitHub Dark Contrast
    commit-decoration-style ="#11ce16" box
    commit-style = "#ffd21a" bold italic
    hunk-header-decoration-style = "#1688f0" box ul
    hunk-header-file-style = "#c63bee" ul bold
    hunk-header-line-number-style = "#ffd21a" box bold
    hunk-header-style = file line-number syntax bold italic
    line-numbers = true
    line-numbers-left-format = "{nm:>1}|"
    line-numbers-left-style = "#1688f0"
    line-numbers-minus-style = "#ff0051" bold
    line-numbers-plus-style = "#03e57f" bold
    line-numbers-right-format = "{np:>1}|"
    line-numbers-right-style = "#1688f0"
    line-numbers-zero-style = "#aaaaaa" italic
    minus-emph-style = syntax bold "#b80000"
    minus-style = syntax "#5d001e"
    plus-emph-style = syntax bold "#007800"
    plus-style = syntax "#004433"
    whitespace-error-style = "#280050"
```

#### Or by appending the `themes.gitconfig` file from this repo to your `~/.config/delta/themes.gitconfig`:

```bash
cat ./themes.gitconfig >> ~/.config/delta/themes.gitconfig
```

#### Then you can use the delta feature like this:

```bash
delta --features=github-dark-contrast ...
```

<br>

## Also look at:

- .tmTheme file for the same theme syntax highlighting for `bat`/`delta`: [github-dark-contrast-theme.tmTheme](https://github.com/Peanutt42/github-dark-contrast-theme.tmTheme)

- neovim theme "GitHub Dark Contrast" which this delta feature is based on: [github-dark-contrast-theme.nvim](https://github.com/Peanutt42/github-dark-contrast-theme.nvim)

- lazygit theme: [github-dark-contrast-theme.lazygit](https://github.com/Peanutt42/github-dark-contrast-theme.lazygit)

- tmux theme: [github-dark-contrast-theme.tmux](https://github.com/Peanutt42/github-dark-contrast-theme.tmux)
