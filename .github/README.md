<p align="center"><strong>English</strong> · <a href="README_ko.md">한국어</a></p>

<p align="center"><img src="../src-tauri/icons/128x128@2x.png" width="128" alt="OpenTypeless logo" /></p>

<h1 align="center">OpenTypeless TinyASR</h1>

<p align="center">AI voice typing for Windows. Speech is recognized on your own PC by TinyASR, then polished by the language model you choose.</p>

<p align="center"><a href="https://github.com/ouor/opentypeless-tinyasr/releases/latest"><strong>Download for Windows</strong></a></p>

<p align="center"><img src="../docs/images/voice-flow-demo.gif" width="760" alt="Dictating into an app" /></p>

This is a fork of [OpenTypeless](https://github.com/tover0314-w/opentypeless), currently based on v1.1.104.

| | OpenTypeless | This fork |
| --- | --- | --- |
| Speech recognition | Cloud services and compatible servers | TinyASR on your PC only |
| Language model | Many providers | OpenAI Compatible or Claude |
| Platforms | Windows, macOS, Linux | Windows x64 |
| Updates | From the original project | From this repository |

The sign-in, upgrade and cloud backup screens of the original project are still in the app. You don't need an account.

## Features

- **Dictation:** speak, and the text goes into the app you are using. Polishing can be turned off.
- **Translation:** speak in one language and get the text in another, or translate selected text.
- **Selected-text editing:** say how to rewrite, shorten or correct the selected text.
- **Ask Anything:** ask a question and read the answer in a small floating card.
- **Personalization:** writing style, instructions per app, a dictionary and correction rules.

| | Default shortcut |
| --- | --- |
| Dictation | `Right Alt` |
| Ask Anything | `Right Alt+Space` |
| Translate selected text | `Right Alt+LeftShift` |

## Install

Download `OpenTypeless_<version>_x64-setup.exe` from [Releases](https://github.com/ouor/opentypeless-tinyasr/releases/latest) and run it. The file is about 156 MB because it contains the speech models; nothing else is downloaded for recognition.

The installer has no Authenticode signature, so Windows SmartScreen may warn about it. You can compare the file with `SHA256SUMS.txt` in the same release.

## Models

<p align="center"><img src="images/models.png" width="760" alt="Model settings with TinyASR and an OpenAI Compatible provider" /></p>

### Speech recognition

TinyASR needs no API key and works offline.

- **Languages:** Korean, English, Japanese, Chinese, Russian and Ukrainian. There is no automatic language detection, so choose the language in **Models**.
- **GPU:** NVIDIA RTX 30, 40 and 50 series. Only the graphics driver is needed. Other PCs use the CPU.
- **Recording length:** 10 minutes by default, up to 60 minutes.

### Language model

| Provider | Address | Notes |
| --- | --- | --- |
| OpenAI Compatible | Any `/chat/completions` server, such as `https://api.openai.com/v1` or `https://api.deepseek.com/v1` | The key field can't be empty. For a local server without a key, enter any text. |
| Claude | `https://api.anthropic.com/v1` | |

## Privacy

Recordings are recognized on your PC and are not sent to a speech service. The recognized text, your instructions, any text you select and the kind of app you are using are sent to the language model you set up. History and the dictionary are stored on your PC, and API keys are stored in Windows Credential Manager.

## Build

The TinyASR engine source is not public, so this repository can't be built on its own. [FORK.md](../FORK.md) (Korean) describes the structure, the build and how new upstream releases are merged.

## License

[MIT](../LICENSE), the same as OpenTypeless. TinyASR is licensed under Apache-2.0. Other notices are in [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
