# docxleaf

[![CI](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml/badge.svg)](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml)
[![Crates.io](https://img.shields.io/crates/v/docxleaf.svg)](https://crates.io/crates/docxleaf)
[![Documentation](https://docs.rs/docxleaf/badge.svg)](https://docs.rs/docxleaf)
[![License](https://img.shields.io/crates/l/docxleaf)](#라이선스)

[English](README.md) | 한국어

DOCX 파일을 Markdown으로 읽는 순수 Rust 라이브러리입니다.

검색 색인이나 언어 모델 도구처럼, 워드 문서에 무엇이 적혀 있고 어떻게 짜여 있는지 알아야 하는 프로그램을 위해 만들었습니다. `.docx`를 GitHub 표와 각주가 들어간 CommonMark로 바꾸고, 워드에서 보이는 구조를 그대로 살립니다. 문서를 그리거나 고치지는 않습니다. 함수 하나로 쓰고, 의존성은 작은 크레이트 두 개(`quick-xml`, `miniz_oxide`)뿐이며, unsafe 코드가 없습니다.

```sh
cargo add docxleaf
```

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("report.docx")?;
    print!("{}", docxleaf::to_markdown(&bytes)?);
    Ok(())
}
```

Rust 1.100 이상이 필요합니다. 클론한 저장소에서 `cargo run --example to_markdown -- report.docx`로 파일 하나를 바로 바꿔 볼 수 있습니다.

## 읽는 것

머리글, 메모, 인용, 중첩된 번호 목록, 병합된 표 칸이 있는 두 쪽짜리 검토 초안은 이렇게 나옵니다.

```markdown
<!-- page 1 -->

<!-- header -->

Draft for review

<!-- /header -->

# Design review

The cache **must**[^c1] be cleared before each run.

> Keep it simple.

Superscript x<sup>2</sup> and caps NOTE

1. Open question
2. Second question
   1. A detail

| Wide |  |
| --- | --- |
| left | right |

<!-- page 2 -->

<!-- header -->

Appendix

<!-- /header -->

# Appendix

End.

[^c1]: **Mina**: Is this still true?
```


- **글과 구조:** 제목과 문서 제목, 문단, 굵게, 기울임, 취소선, `<u>` 밑줄, `<mark>` 형광펜, 위첨자와 아래첨자, 인용 블록, 그리고 스타일이나 고정폭 글꼴로 알아본 코드 블록과 인라인 코드.
- **목록:** 워드가 매기는 `iii)`, `2.1` 같은 번호를 그대로 쓴 글머리표와 번호 목록. 단계와 들여쓰기에 따라 중첩합니다.
- **표:** GitHub 표로 옮깁니다. 병합된 칸은 한 번만 보이고(짧은 행 이름은 걸친 행마다 다시 적습니다), 칸 안의 목록은 인라인 `<ul>`, `<ol>`로, 표 안의 표는 `colspan`, `rowspan`이 있는 인라인 HTML로 옮깁니다.
- **링크와 주석:** 하이퍼링크, `<a id>` 앵커를 붙인 책갈피 링크(목차가 그대로 동작합니다), 각주, 미주, 그리고 메모는 해당 글 옆의 각주로 옮깁니다.
- **쪽:** 파일에 새 쪽이 기록된 자리에 표시를 넣고, 그 쪽의 머리글과 바닥글, `PAGE`와 `NUMPAGES` 번호를 채웁니다.
- **그 밖의 내용:** LaTeX로 옮긴 수식, 텍스트 상자, 목록으로 옮긴 SmartArt, 데이터 표로 옮긴 차트, 대체 텍스트와 경로로 나타낸 이미지, 루비(후리가나), 유니코드로 옮긴 `Symbol`, `Wingdings` 글꼴 문자.
- **변경 내용 추적**은 모두 수락한 것처럼 읽고, 숨긴 글은 뺍니다.

색, 글꼴, 크기, 배치는 일부러 뺍니다. 이미지 파일도 `Options::embed_images(true)`로 요청할 때만 넣습니다. 그러면 그림마다 한 번씩 끝에 `data:` URI로 적고, 쓰인 곳에서는 `![alt][image-1]`처럼 참조합니다. 언어 모델이나 직접 만든 렌더러를 위한 기능이라 GitHub 미리 보기에서는 보이지 않습니다. 무엇을 어떻게 읽는지 전체 목록은 [docs/architecture/reading.md](https://github.com/mathbook3948/docxleaf/blob/main/docs/architecture/reading.md)에 있습니다.

## 출처를 모르는 파일

DOCX 파일은 신뢰할 수 없는 입력으로 다룹니다. docxleaf는 어떤 파일에도 패닉하지 않고, 일부러 부풀게 만든 파일이라도 걸리는 시간과 결과 크기가 파일 크기에 비례합니다. `Limits`로 압축을 푸는 양, 파싱한 XML이 차지하는 메모리, XML 중첩 깊이를 제한합니다. 한도를 바꾸려면 `Options`에 담아 `to_markdown_with`에 넘기세요. 실패하면 `Error`의 `ErrorKind`가 암호가 걸린 파일인지, 예전 `.doc` 파일인지처럼 이유를 알려 줍니다. `upload` 예제에서 둘 다 볼 수 있고, `--embed-images` 플래그를 주면 `Options::embed_images`가 켜집니다.

```sh
cargo run --example upload -- report.docx
```

모든 변경은 mammoth.js, python-docx, docx2python, Apache POI, docx4j, markitdown의 테스트 파일과 기대 결과로 검사합니다. CI는 읽기 코드가 바뀔 때마다, 그리고 매주 한 번 이 프로젝트들의 DOCX 파일 1675개를 모두 읽어 패닉과 시간 초과를 확인합니다. [tests/corpus](https://github.com/mathbook3948/docxleaf/tree/main/crates/docxleaf/tests/corpus)를 보세요.

아직 초기 개발 단계라 1.0 전까지 API가 바뀔 수 있습니다.

## 성능

같은 생성 파일을 한 컴퓨터에서 Markdown으로 바꾼 결과입니다. 위의 세 행은 한 프로세스에서 미리 돌린 뒤 여러 번 바꾼 시간의 중앙값이고, 메모리는 한 번만 바꾸는 별도 프로세스의 최대 사용량입니다. pandoc은 한 프로세스 안에서 반복할 수 없어 메모리만 적었습니다. 아래 세 행은 모든 도구를 새 프로세스로 돌린 결과라 시작 시간까지 들어가며, 같은 조건으로 비교한 숫자입니다.

| 입력 | docxleaf | mammoth.js | markitdown | pandoc | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- |
| 한 쪽 | 4.4 ms, 3.5 MiB | 8.3배 느림, 76 MiB | 28배 느림, 107 MiB | 해당 없음(프로세스 단위만), 120 MiB | 1.0배 느림, 24 MiB | 4.0배 느림, 653 MiB |
| 300쪽 보고서 | 42.5 ms, 11.5 MiB | 12배 느림, 242 MiB | 69배 느림, 172 MiB | 해당 없음(프로세스 단위만), 241 MiB | 45배 느림, 77 MiB | 83배 느림, 715 MiB |
| 표 200개 | 132.2 ms, 38.4 MiB | 16배 느림, 653 MiB | 105배 느림, 391 MiB | 해당 없음(프로세스 단위만), 523 MiB | 75배 느림, 246 MiB | 53배 느림, 786 MiB |
| 한 쪽, 새 프로세스 | 6 ms | 157 ms, 24배 느림 | 421 ms, 66배 느림 | 93 ms, 15배 느림 | 63 ms, 9.9배 느림 | 3443 ms, 536배 느림 |
| 300쪽 보고서, 새 프로세스 | 50 ms | 664 ms, 13배 느림 | 3614 ms, 72배 느림 | 1816 ms, 36배 느림 | 1975 ms, 40배 느림 | 6783 ms, 136배 느림 |
| 표 200개, 새 프로세스 | 152 ms | 2067 ms, 14배 느림 | 14970 ms, 99배 느림 | 4807 ms, 32배 느림 | 9792 ms, 65배 느림 | 10298 ms, 68배 느림 |

pandoc은 자기 메모리를 알려 주지 않아서 작은 런처로 쟀습니다. 런처 자체가 약 12 MiB를 쓰므로 런처로 잰 값은 모두 그 이상입니다.

속도만으로는 결과가 맞는지 알 수 없으니, 같은 실행에서 기능마다 정답이 있는 작은 파일을 하나씩 바꿔 도구별 Markdown을 검사합니다. 19개는 docxleaf가 목표로 삼은 기능이고, 나머지 16개는 다른 도구가 내세우는 기능(주로 mammoth.js README와 pandoc 설명서)과 ECMA-376 명세에서 가져왔습니다.

| 통과한 기능 | docxleaf | mammoth.js | markitdown | pandoc | python-docx | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- | --- |
| docxleaf의 19개 | 19 | 12 | 11 | 14 | 2 | 9 | 11 |
| 다른 도구와 명세에서 가져온 16개 | 16 | 5 | 6 | 15 | 0 | 1 | 6 |
| 전체 35개 | 35 | 17 | 17 | 29 | 2 | 10 | 17 |

작은 대문자, 밑줄, 표 안의 표는 인라인 HTML로 통과하고, 내장 이미지는 `Options::embed_images(true)`를 켰을 때만 통과합니다. python-docx 열은 변환기가 아니라 이 벤치마크용으로 만든 단순 텍스트 리더입니다. docling은 n단계 제목을 n+1단계로 써서, 제목 행은 단계 때문에만 실패합니다. 기능 목록은 docxleaf 쪽에서 골랐으니 순위가 아니라 어떤 도구가 무엇을 다루는지 보는 참고 자료로 봐 주세요.

기능별 표, 도구마다 내놓은 결과, 측정한 컴퓨터, 버전, 메모리 측정 방법은 [bench/results.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/results.md)와 [bench/README.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/README.md)에 있습니다. `python3 bench/run.py`로 전부 다시 돌릴 수 있습니다.

## 기여

가장 도움이 되는 건 잘못 읽히는 DOCX 파일을 담은 버그 제보입니다. 빌드와 테스트 방법은 [CONTRIBUTING.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/CONTRIBUTING.md)에 있습니다. 패닉, 멈춤, 메모리 고갈을 일으키는 파일은 [SECURITY.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/SECURITY.md)에 적힌 대로 비공개로 알려 주세요. 변경 내역은 [CHANGELOG.md](https://github.com/mathbook3948/docxleaf/blob/main/CHANGELOG.md)에 있습니다.

## 라이선스

다음 두 라이선스 중 원하는 쪽을 골라 쓸 수 있습니다.

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/mathbook3948/docxleaf/blob/main/LICENSE-APACHE) 또는 <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/mathbook3948/docxleaf/blob/main/LICENSE-MIT) 또는 <https://opensource.org/licenses/MIT>)

따로 밝히지 않는 한, 이 프로젝트에 넣으려고 보낸 기여는 Apache-2.0 라이선스의 정의에 따라 추가 조건 없이 위 두 라이선스로 제공됩니다.
