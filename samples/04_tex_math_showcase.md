# TeX 수식 조판 테스트 — $E = mc^2$

Graphite `v1.0.2`는 **완전 오프라인 KaTeX v0.19.5** 엔진을 내장하여, 인터넷 연결 없이도 인라인 수식($\alpha + \beta = \gamma$), 블록 수식, 행렬, 정렬 수식 및 ```` ```math ```` 펜스 블록을 선명하게 조판합니다.

## 1. 인라인 수식 및 코드 리터럴 보존

- 질량-에너지 등가: $E = mc^2$, 오일러 항등식: $e^{i\pi} + 1 = 0$
- 시간 복잡도: $O(n \log n)$, 근의 공식: $x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$
- 리터럴 코드 보호: `$100`, `$E = mc^2$` 는 수식으로 변환되지 않아야 합니다.

```rust
let budget = "$100 + $200";
println!("{budget}");
```

## 2. 디스플레이 블록 수식 (`$$...$$`)

$$\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}$$

$$
\begin{aligned}
\nabla \cdot \mathbf{E} &= \frac{\rho}{\varepsilon_0} \\
\nabla \cdot \mathbf{B} &= 0 \\
\nabla \times \mathbf{E} &= -\frac{\partial \mathbf{B}}{\partial t} \\
\nabla \times \mathbf{B} &= \mu_0 \mathbf{J} + \mu_0 \varepsilon_0 \frac{\partial \mathbf{E}}{\partial t}
\end{aligned}
$$

### 행렬 및 합계 기호

$$A = \begin{pmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{pmatrix}, \qquad \sum_{k=1}^{n} k^2 = \frac{n(n+1)(2n+1)}{6}$$

## 3. 펜스 수식 블록 (```` ```math ````)

```math
f(x) = \frac{1}{\sigma\sqrt{2\pi}} \exp\left(-\frac{(x-\mu)^2}{2\sigma^2}\right)
```

> **인용구 안의 수식**: 이차방정식 판별식 $D = b^2 - 4ac > 0$ 이면 서로 다른 두 실근을 가집니다.

<!-- pagebreak -->

## 4. 표 내부 수식 및 오류·보안 검증

| 항목 | 수식 표현 | 설명 |
| :--- | :---: | :--- |
| 피타고라스 정리 | $a^2 + b^2 = c^2$ | 직각삼각형 변의 관계 |
| 조합론 | $\binom{n}{k} = \frac{n!}{k!(n-k)!}$ | 이항 계수 |
| 수렴 급수 | $\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}$ | 바젤 문제 |

### 잘못된 수식 및 XSS 차단 확인

- 존재하지 않는 매크로(빨간색 오류 표시 확인): $\unknowncmd{x}$
- 위험한 링크 명령 차단(`trust: false`): $\href{javascript:alert(1)}{blocked}$
- 수식 내부 스크립트 차단(`ammonia` 정제): $<script>alert(1)</script>$

```latex
\frac{a}{b} \quad % latex 코드 블록은 리터럴 코드로 유지됩니다
```
