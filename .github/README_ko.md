<p align="center"><a href="README.md">English</a> · <strong>한국어</strong></p>

<p align="center"><img src="../src-tauri/icons/128x128@2x.png" width="128" alt="OpenTypeless 로고" /></p>

<h1 align="center">OpenTypeless TinyASR</h1>

<p align="center">Windows용 AI 음성 입력. 음성은 내 PC에서 TinyASR가 인식하고, 문장은 직접 고른 언어 모델이 다듬습니다.</p>

<p align="center"><a href="https://github.com/ouor/opentypeless-tinyasr/releases/latest"><strong>Windows용 다운로드</strong></a></p>

<p align="center"><img src="../docs/images/voice-flow-demo.gif" width="760" alt="앱에 받아쓰는 모습" /></p>

[OpenTypeless](https://github.com/tover0314-w/opentypeless)의 포크이며, 지금은 v1.1.104를 바탕으로 합니다.

| | OpenTypeless | 이 포크 |
| --- | --- | --- |
| 음성 인식 | 클라우드 서비스와 호환 서버 | 내 PC의 TinyASR만 |
| 언어 모델 | 여러 제공자 | OpenAI Compatible 또는 Claude |
| 지원 환경 | Windows, macOS, Linux | Windows x64 |
| 업데이트 | 원본 프로젝트 | 이 저장소 |

원본의 로그인, 업그레이드, 클라우드 백업 화면은 앱에 남아 있습니다. 계정은 없어도 됩니다.

## 기능

- **받아쓰기:** 말하면 쓰고 있는 앱에 글이 들어갑니다. 문장 다듬기는 끌 수 있습니다.
- **번역:** 말한 내용을 다른 언어로 쓰거나 선택한 글을 번역합니다.
- **선택한 글 편집:** 선택한 글을 어떻게 고치고 줄일지 말로 시킵니다.
- **무엇이든 묻기:** 질문하면 작은 창에 답이 나옵니다.
- **개인화:** 문체, 앱별 지시, 사전, 교정 규칙을 정합니다.

| | 기본 단축키 |
| --- | --- |
| 받아쓰기 | `Right Alt` |
| 무엇이든 묻기 | `Right Alt+Space` |
| 선택한 글 번역 | `Right Alt+LeftShift` |

## 설치

[Releases](https://github.com/ouor/opentypeless-tinyasr/releases/latest)에서 `OpenTypeless_<버전>_x64-setup.exe`를 받아 실행합니다. 음성 모델이 들어 있어 약 156MB이며, 음성 인식을 위해 따로 내려받는 것은 없습니다.

설치 파일에 Authenticode 서명이 없어 Windows SmartScreen 경고가 나올 수 있습니다. 같은 릴리스의 `SHA256SUMS.txt`와 파일을 비교할 수 있습니다.

## 모델

<p align="center"><img src="images/models.png" width="760" alt="TinyASR와 OpenAI Compatible을 쓰는 모델 설정" /></p>

### 음성 인식

TinyASR는 API 키가 필요 없고 인터넷 없이 동작합니다.

- **언어:** 한국어, 영어, 일본어, 중국어, 러시아어, 우크라이나어. 자동 감지가 없으므로 **모델**에서 언어를 고릅니다.
- **GPU:** NVIDIA RTX 30, 40, 50 시리즈. 그래픽 드라이버만 있으면 됩니다. 다른 PC에서는 CPU를 씁니다.
- **녹음 길이:** 기본 10분, 최대 60분.

### 언어 모델

| 제공자 | 주소 | 참고 |
| --- | --- | --- |
| OpenAI Compatible | `https://api.openai.com/v1`, `https://api.deepseek.com/v1` 등 `/chat/completions`를 지원하는 서버 | 키 칸은 비울 수 없습니다. 키가 없는 로컬 서버라면 아무 글자나 넣습니다. |
| Claude | `https://api.anthropic.com/v1` | |

## 개인정보

녹음은 내 PC에서 인식하며 음성 인식 서비스로 보내지 않습니다. 인식된 글, 지시, 선택한 글, 쓰고 있는 앱의 종류는 설정한 언어 모델로 보냅니다. 기록과 사전은 내 PC에, API 키는 Windows 자격 증명 관리자에 저장합니다.

## 빌드

TinyASR 엔진 소스는 공개되어 있지 않아 이 저장소만으로는 빌드할 수 없습니다. 구조, 빌드, 원본 릴리스 병합 방법은 [FORK.md](../FORK.md)에 있습니다.

## 라이선스

OpenTypeless와 같은 [MIT](../LICENSE)입니다. TinyASR는 Apache-2.0입니다. 다른 고지는 [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)에 있습니다.
