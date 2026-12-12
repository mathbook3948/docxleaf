# docxleaf

[![CI](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml/badge.svg)](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml)
[![Crates.io](https://img.shields.io/crates/v/docxleaf.svg)](https://crates.io/crates/docxleaf)
[![Documentation](https://docs.rs/docxleaf/badge.svg)](https://docs.rs/docxleaf)
[![License](https://img.shields.io/crates/l/docxleaf)](#라이선스)

[English](README.md) | 한국어

DOCX 파일을 Markdown으로 변환하는 순수 Rust 라이브러리입니다.

검색 인덱스나 언어 모델용 도구처럼, 워드 문서의 내용과 구조를 알아야 하는 프로그램을 위해 만들었습니다. `.docx`를 GitHub 표와 각주를 쓰는 CommonMark로 바꾸고, 워드에서 보이는 구조를 그대로 살립니다. 문서를 렌더링하거나 편집하지는 않습니다. 함수 하나만 호출하면 되고, 의존성은 작은 크레이트 두 개(`quick-xml`, `miniz_oxide`)뿐이며, unsafe 코드가 없습니다.

실제 워드 문서의 한 섹션과, docxleaf가 이를 변환한 Markdown을 손대지 않고 그대로 보여 드립니다.

<table>
<tr>
<th>입력 DOCX</th>
<th>docxleaf 출력</th>
</tr>
<tr>
<td width="440" valign="top"><img src="https://raw.githubusercontent.com/mathbook3948/docxleaf/main/.github/assets/showcase.png" alt="docx4j Getting Started 가이드의 A word about Jaxb 섹션. 제목, 들여쓴 설명이 있는 글머리 기호 목록 두 개, 여러 줄짜리 행이 있는 3열 표가 다음 페이지까지 이어집니다" width="420"></td>
<td width="420" valign="top">

## <a id="_Toc6203451051"></a>A word about Jaxb

docx4j uses JAXB to marshall and unmarshall the XML parts in a docx/pptx/xlsx.

Docx4j supports 2 major JAXB implementations:

- the Sun/Oracle/"Reference" implementation; to use this you need docx4j-JAXB-ReferenceImpl

  You can also use the JAXB reference implementation (eg v2.2.4).  If you want to use that in preference to the version included in the JDK, do so using the endorsed directory mechanism.

- Moxy.  To use this, you need docx4j-JAXB-MOXy.

There is also:

- the JAXB in Java 8 implementation; to use this, you need the docx4j-JAXB-Internal jar. You can also use this with Java 9.  But not Java 11, since Java 11 does not ship JAXB anymore.
- IBM's (in WebSphere).  By default, WebSphere uses com.ibm.xml.xlxp2.jaxb, which has the concept of fallback/ MarshallerProxy.  The actual implementation it uses is in com.ibm.jaxb.tools.jar.

This table shows which docx4j versions align with JAXB spec versions:

| **JAXB version** | **Namespace** | **Docx4j version** |
| --- | --- | --- |
| JAXB 4.0 | jakarta.xml.bind | Docx4j 17.0.x<br>Docx4j 11.5.x |
| JAXB 3.0 | jakarta.xml.bind | Docx4j 11.4.x |
| JAXB 2.x | javax.xml.bind | Docx4j to 11.3.2<br>Docx4j 8.x |

</td>
</tr>
</table>

문서는 docx4j의 공식 가이드인 [Docx4j - Getting Started](https://github.com/plutext/docx4j/blob/568acb417123/docs/Docx4j_GettingStarted.docx)이고, [Apache License 2.0](https://github.com/plutext/docx4j/blob/568acb417123/LICENSE)을 따릅니다. 그림은 이 섹션을 LibreOffice로 렌더링한 것으로, 중간에 페이지가 넘어갑니다. 파일과 이 예시를 다시 만드는 스크립트는 [.github/assets](https://github.com/mathbook3948/docxleaf/tree/main/.github/assets)에 있습니다.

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

Rust 1.100 이상이 필요합니다. 저장소를 클론했다면 `cargo run --example to_markdown -- report.docx`로 파일 하나를 바로 변환해 볼 수 있습니다.

## 지원하는 것

헤더, 메모, 인용문, 중첩된 번호 목록, 병합된 셀이 있는 두 페이지짜리 검토용 초안은 이렇게 변환됩니다.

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


- **텍스트와 구조:** 제목과 문서 제목, 문단, 굵게, 기울임, 취소선, 밑줄(`<u>`), 형광펜(`<mark>`), 위첨자와 아래첨자, 인용문, 그리고 스타일이나 고정폭 폰트로 판단한 코드 블록과 인라인 코드.
- **목록:** 워드가 계산한 `iii)`, `2.1` 같은 번호를 그대로 쓰는 글머리 기호 목록과 번호 목록. 수준과 들여쓰기에 따라 중첩합니다.
- **표:** GitHub 표로 변환합니다. 병합된 셀은 한 번만 나오고(짧은 행 제목은 병합된 행마다 반복), 셀 안의 목록은 인라인 `<ul>`, `<ol>`로, 표 안의 표는 `colspan`, `rowspan`을 쓴 인라인 HTML로 바꿉니다.
- **링크와 주석:** 하이퍼링크, `<a id>` 앵커를 붙인 책갈피 링크(목차 링크도 그대로 동작), 각주, 미주, 그리고 본문 옆 각주로 옮긴 메모.
- **페이지:** 파일에 새 페이지가 기록된 위치에 표시를 넣고, 그 페이지의 헤더, 푸터와 `PAGE`, `NUMPAGES` 필드 값을 채웁니다.
- **그 밖의 요소:** LaTeX로 바꾼 수식, 텍스트 상자, 목록으로 바꾼 SmartArt, 데이터 표로 바꾼 차트, 대체 텍스트와 경로로 표시한 이미지, 루비(후리가나), 유니코드로 바꾼 `Symbol`, `Wingdings` 폰트 문자.
- **변경 내용 추적**은 모두 수락한 상태로 읽고, 숨긴 텍스트는 뺍니다.
- **예전 `.doc` 파일**(Word 97~2003)도 같은 함수로 읽고, Word 6과 Word 95 파일도 읽습니다. 지금은 본문, 제목, 목록, 표, 글자 서식, 각주, 미주, 메모, 머리글과 바닥글, 링크와 책갈피, 텍스트 상자, 그림, LaTeX 수식, 양식의 확인란과 드롭다운, 페이지와 구역 나눔, 필드 값까지 읽습니다.

색, 폰트, 크기, 레이아웃은 일부러 뺍니다. 이미지 파일도 기본으로는 넣지 않고, `Options::embed_images(true)`를 켰을 때만 넣습니다. 이때 그림마다 한 번씩 문서 끝에 `data:` URI로 정의하고, 본문에서는 `![alt][image-1]`처럼 참조합니다. 언어 모델이나 직접 만든 렌더러에서 쓰라고 만든 기능이라 GitHub 미리보기에서는 이미지가 보이지 않습니다. 무엇을 어떻게 변환하는지는 [docs/architecture/reading.md](https://github.com/mathbook3948/docxleaf/blob/main/docs/architecture/reading.md)에 모두 정리되어 있습니다.

## 출처를 알 수 없는 파일

DOCX 파일은 신뢰할 수 없는 입력으로 다룹니다. docxleaf는 어떤 파일에서도 패닉하지 않고, 크기를 부풀리도록 만든 파일이라도 처리 시간과 출력 크기가 파일 크기에 비례합니다. `Limits`로 압축 해제량, 파싱한 XML이 차지하는 메모리, XML 중첩 깊이를 제한하며, 직접 정한 한도는 `Options`에 담아 `to_markdown_with`에 넘기면 됩니다. 실패하면 `Error`의 `ErrorKind`로 암호가 걸린 파일인지, Word 6보다 오래된 `.doc`인지 같은 원인을 알 수 있습니다. `upload` 예제가 이 둘을 보여 주고, `--embed-images` 플래그로 `Options::embed_images`를 켤 수 있습니다.

```sh
cargo run --example upload -- report.docx
```

모든 변경은 mammoth.js, python-docx, docx2python, Apache POI, docx4j, markitdown의 테스트 파일과 기대 결과로 검사합니다. 또한 리더 코드가 바뀔 때마다, 그리고 매주 한 번 CI가 이 프로젝트들의 DOCX 파일 1675개와 `.doc` 파일 174개를 모두 읽어 패닉이나 시간 초과가 없는지 확인합니다. 자세한 내용은 [tests/corpus](https://github.com/mathbook3948/docxleaf/tree/main/crates/docxleaf/tests/corpus)를 참고하세요.

아직 초기 개발 단계라 1.0 전까지는 API가 바뀔 수 있습니다.

## 성능

같은 생성 파일을 한 머신에서 Markdown으로 변환한 결과입니다. 위 세 행은 한 프로세스에서 워밍업한 뒤 반복 변환한 시간의 중앙값과, 한 번만 변환하는 별도 프로세스의 최대 메모리입니다. pandoc은 한 프로세스 안에서 반복 실행할 수 없어서 메모리만 적었습니다. 아래 세 행은 모든 도구를 새 프로세스로 실행해 시작 시간까지 포함한 결과로, 같은 조건에서 비교한 수치입니다.

| 입력 | docxleaf | mammoth.js | markitdown | pandoc | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- |
| 1페이지 | 3.8 ms, 3.9 MiB | 9.4배 느림, 75 MiB | 31배 느림, 107 MiB | 측정 불가(프로세스 단위만), 116 MiB | 1.2배 느림, 24 MiB | 4.7배 느림, 653 MiB |
| 300페이지 보고서 | 34.4 ms, 12.0 MiB | 13배 느림, 241 MiB | 87배 느림, 172 MiB | 측정 불가(프로세스 단위만), 241 MiB | 54배 느림, 77 MiB | 98배 느림, 715 MiB |
| 표 200개 | 110.6 ms, 39.1 MiB | 13배 느림, 738 MiB | 122배 느림, 391 MiB | 측정 불가(프로세스 단위만), 523 MiB | 80배 느림, 245 MiB | 62배 느림, 786 MiB |
| 1페이지, 새 프로세스 | 5 ms | 147 ms, 28배 느림 | 451 ms, 85배 느림 | 103 ms, 19배 느림 | 66 ms, 12배 느림 | 3233 ms, 606배 느림 |
| 300페이지 보고서, 새 프로세스 | 38 ms | 641 ms, 17배 느림 | 3312 ms, 86배 느림 | 1743 ms, 45배 느림 | 1907 ms, 50배 느림 | 6397 ms, 166배 느림 |
| 표 200개, 새 프로세스 | 124 ms | 1765 ms, 14배 느림 | 13443 ms, 109배 느림 | 4316 ms, 35배 느림 | 8887 ms, 72배 느림 | 9872 ms, 80배 느림 |

pandoc은 스스로 메모리 사용량을 알려 주지 않아서 작은 런처 프로세스로 측정했습니다. 런처 자체가 약 12 MiB를 쓰기 때문에 런처로 잰 값은 모두 이보다 큽니다.

빠르다고 결과가 정확한 것은 아니므로, 같은 실행에서 기능마다 정답을 정해 둔 작은 파일을 하나씩 변환해 도구별 출력도 검사합니다. 19개는 docxleaf가 목표로 삼은 기능이고, 나머지 16개는 다른 도구들이 내세우는 기능(주로 mammoth.js README와 pandoc 매뉴얼)과 ECMA-376 명세에서 골랐습니다.

| 통과한 기능 | docxleaf | mammoth.js | markitdown | pandoc | python-docx | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- | --- |
| docxleaf의 19개 | 19 | 12 | 11 | 14 | 2 | 9 | 11 |
| 다른 도구와 명세에서 가져온 16개 | 16 | 5 | 6 | 15 | 0 | 1 | 6 |
| 전체 35개 | 35 | 17 | 17 | 29 | 2 | 10 | 17 |

작은 대문자, 밑줄, 표 안의 표는 인라인 HTML로 통과하고, 이미지 포함은 `Options::embed_images(true)`를 켰을 때만 통과합니다. python-docx 열은 변환기가 아니라 이 벤치마크를 위해 만든 단순 텍스트 추출기입니다. docling은 n단계 제목을 n+1단계로 출력해서 제목 항목은 수준 차이 하나 때문에 실패합니다. 기능 목록은 docxleaf 쪽에서 골랐으므로 순위표가 아니라 도구별로 무엇을 지원하는지 비교하는 참고 자료로 봐 주세요.

기능별 결과, 도구마다의 출력, 측정 환경, 버전, 메모리 측정 방법은 [bench/results.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/results.md)와 [bench/README.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/README.md)에 있습니다. `python3 bench/run.py`로 전체를 다시 실행할 수 있습니다.

## 기여

가장 큰 도움은 잘못 변환되는 DOCX 파일을 첨부한 버그 제보입니다. 빌드와 테스트 방법은 [CONTRIBUTING.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/CONTRIBUTING.md)에 있습니다. 패닉이나 멈춤, 메모리 고갈을 일으키는 파일은 [SECURITY.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/SECURITY.md)에 적힌 대로 비공개로 알려 주세요. 변경 내역은 [CHANGELOG.md](https://github.com/mathbook3948/docxleaf/blob/main/CHANGELOG.md)에 있습니다.

## 라이선스

다음 두 라이선스 중 원하는 쪽을 골라 쓸 수 있습니다.

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/mathbook3948/docxleaf/blob/main/LICENSE-APACHE) 또는 <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/mathbook3948/docxleaf/blob/main/LICENSE-MIT) 또는 <https://opensource.org/licenses/MIT>)

따로 밝히지 않는 한, 이 프로젝트에 넣으려고 보낸 기여는 Apache-2.0 라이선스의 정의에 따라 추가 조건 없이 위 두 라이선스로 제공됩니다.
