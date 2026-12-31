# OpenTypeless 포크

원본(`tover0314-w/opentypeless`)의 릴리스를 그대로 따라가면서 아래만 다르다.

- 음성 인식은 TinyASR 하나뿐이다. 이 PC에서 직접 인식하며 Windows에서만 된다.
- 언어 모델은 OpenAI Compatible과 Claude 둘뿐이다.
- 업데이트는 이 포크의 릴리스에서 받는다.

## 구조

원본 파일은 되도록 고치지 않는다. 포크의 코드는 따로 있고, 원본에는 그것을 부르는 짧은 줄만 넣는다.

| 위치 | 내용 |
|---|---|
| `src-tauri/src/fork/` | TinyASR 엔진, 설정 이전, 다른 음성 인식 차단 |
| `src/fork/overlay/` | 원본 화면을 대신하는 파일. `src/fork/overlay/<경로>`가 있으면 빌드할 때 `src/<경로>` 대신 쓰인다 |
| `src/fork/overlay-base.json` | 대신한 원본 파일의 마지막 확인 상태 |
| `src-tauri/tauri.windows.conf.json` | 언어 팩과 업데이트 주소. Tauri가 `tauri.conf.json`에 합친다 |
| `scripts/release-local/` | 로컬 빌드와 릴리스 |
| `.github/README.md`, `.github/README_ko.md` | 이 포크의 README. GitHub는 맨 위 `README.md`보다 이것을 먼저 보여 준다 |

원본의 다른 음성 인식 코드는 소스에 남아 있지만 앱에서는 고를 수도, 실행할 수도 없다. 지우면 원본이 그 파일을 고칠 때마다 충돌한다.

원본 파일에서 고친 곳은 다음 명령으로 본다. `v1.1.104`는 마지막으로 합친 원본 태그다.

```powershell
git diff v1.1.104 --stat --diff-filter=M
```

## 새 원본 릴리스 합치기

1. `git fetch https://github.com/tover0314-w/opentypeless.git tag <태그> --no-tags`
2. `git merge <태그>`
3. 충돌이 나면 원본 쪽을 고르고 포크의 짧은 줄을 다시 넣는다. `src-tauri/Cargo.lock`은 원본 것을 고른 뒤 `src-tauri`에서 `cargo metadata --format-version 1 > $null`로 채운다.
4. `npx vitest run --config vitest.fork.config.ts`를 돌린다. "unchanged since its last review"가 실패하면 원본이 바꾼 내용을 `src/fork/overlay`에 반영할지 정하고, 나온 값을 `overlay-base.json`에 적는다.
5. 원본 테스트도 모두 돌린다. 원본 테스트는 고치지 않은 원본 화면을 검사한다.
6. 이 문서와 `.github`의 두 README에 적힌 원본 버전을 고친다.

원본에 새 음성 인식이나 언어 모델이 추가되어도 앱에는 나타나지 않는다.

## 빌드

TinyASR 소스는 이 저장소에 없다. `../qnn/tinyasr-qnn/tinyasr.rust`에 있어야 한다. 언어 팩은 처음 한 번 가져온다.

```powershell
pwsh scripts/release-local/fetch-tinyasr.ps1
```

Node 25 이상에서는 원본 화면 테스트에 `$env:NODE_OPTIONS = '--no-experimental-webstorage'`가 필요하다.

원본의 `byok_http_error_does_not_echo_the_configured_key`는 Windows에서 자주 실패한다. v1.1.104 원본만 빌드해도 그렇다.

실제 녹음과 실제 언어 모델로 하는 시험은 `src-tauri/src/fork/live_tests.rs`에 있다.
