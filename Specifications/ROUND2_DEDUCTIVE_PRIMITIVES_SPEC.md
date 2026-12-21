# Project SY — Clean Round 2 Deductive Primitives Specification

**Ticket:** `TICKET-CENTCOM-SY-STEP-C-001`  
**Source Database:** `local-postgres` (`127.0.0.1:5432`, `sovereign_db`)  
**Source Tables:** `public.extracted_primitives_v2` (`60,296` rows across `214` non-empty chunks) and `public.chunk` (`220` chunks)  
**Source Workflow:** `Project_SY_Deterministic_Vector_Engine_v2` (`5Y2Ypbk91f77IqlN`, execution `8796`)  
**Companion Data Catalog:** `/Users/edmondwebb/sovereign-vault/project_sy/extractions/ROUND2_CLEAN_DEDUCTION_CATALOG.json` (`sha256: 57639dc12ebd9bce13cfff7221e79a2fb1f52f4afb6ecd2f1a223f7ce72b798c`)  

---

## 0. Verified Corpus & Provenance Baseline

1. **Committed Grounded Rows (`public.extracted_primitives_v2`):** `60,296`
   - `yetzirah` (`67` non-empty chunks, `17,613` UTF-8 bytes): `2,212` rows
     - `census`: `2,172` (`תיבה`: `1,994`, `מספר`: `111`, `אותיות`: `67`)
     - `relation`: `20` (`על`: `8`, `אל`: `5`, `בין`: `3`, `כנגד`: `2`, `חמש כנגד חמש`: `1`, `מן`: `1`)
     - `invariant`: `20` (`שלילה_מוחלטת`: `9`, `ברית`: `6`, `גבול_שלילה`: `2`, `חתימה`: `2`, `שיווי_משקל`: `1`)
   - `raziel` (`147` non-empty chunks, `516,063` UTF-8 bytes): `58,084` rows
     - `census`: `56,808` (`תיבה`: `56,338`, `מספר`: `323`, `אותיות`: `147`)
     - `relation`: `1,253` (`על`: `639`, `מן`: `225`, `אל`: `151`, `בין`: `97`, `כנגד`: `88`, `סביב`: `28`, `בתוך`: `25`)
     - `invariant`: `23` (`ברית`: `13`, `שלילה_מוחלטת`: `6`, `חתימה`: `4`)
2. **Accounted Rejections (`public.extraction_rejections`):** `6` rows (`zero_byte_flyleaf` on `raziel` `ord` `3, 5, 6, 57, 146, 147`). Total chunks accounted: `214 + 6 = 220 / 220`.
3. **Methodology Rule:** Every primitive below is deduced strictly from verified spans in `public.extracted_primitives_v2` and `public.chunk`. All Hebrew terms remain raw tokens without parenthetical English or computer-science glosses.

---

## 1. Part I — Coding Language Primitives & Grammar

### 1.1 Atomic Carrier Sets (`אותיות` & `מספר`)
- **Primary Generator Set:** `22` `אותיות` (`עשרים ושתים` — `yetzirah` `ord=10`, `pu=03eaac9f-d0cc-491f-88eb-c6fdb9cba1b6`, `[47:68]`, `th=6fa12420d183...`; `raziel` `3` occurrences).
- **Strict Partition of the `22`:** `3 + 7 + 12 = 22`:
  - `3` (`שלש`, `20`× in `yetzirah`): `אמות` (`אמ"ש`, `9`× in `yetzirah`).
  - `7` (`שבע`, `11`× in `yetzirah`, `שבעה`, `6`×): `כפולות` (`בג"ד כפר"ת`, `8`× in `yetzirah`).
  - `12` (`שנים עשר`, `2`×; `שתים עשרה`, `2`×; `י"ב`, `10`×): `פשוטות` (`הו"ז חט"י לנ"ס עצ"ק`, `7`× in `yetzirah`).
- **Bounded Register Set:** `10` (`עשר`, `16`× in `yetzirah`; `עשרה`, `4`×): `ספירות` / `ספריות` (`9`× in `yetzirah`, `23`× in `raziel`).
- **Opening Instrument Set:** `32` (`שלשים ושתים` — `yetzirah` `ord=1`, `pu=8466e1e4-9b2e-4263-8a52-2d06f1dcc85c`, `[2:25]`).
- **Pairwise Gate Space:** `231` (`רל"א` — `yetzirah` `ord=22`, `pu=4b160b67-511a-429a-84e6-26537bb096df`, `[52:61]`, `C(22,2) = 231`).
- **Factorial Permutation Space:** `2! = 2, 3! = 6, 4! = 24, 5! = 120, 6! = 720, 7! = 5040` (`yetzirah` `ord=52`, `pu=100e82ee-ff6c-4c5f-80cf-dbddffc91ff8`, `sha=58ef202e0161`), with explicit unbounded continuation rule: `מכאן ואילך צא וחשוב מה שאין הפה יכול לדבר ואין האזן יכולה לשמוע`.

### 1.2 Inceptive Triadic Mode (`ס-פ-ר`)
- Attested at `yetzirah` `ord=1` (`pu=8466e1e4-9b2e-4263-8a52-2d06f1dcc85c`):
  - `בספר` (`[278:286]`, `th=0e1fdea7166f`)
  - `וספר` (`[287:295]`, `th=2d0d98f1cd15`)
  - `וספור` (`[296:306]`, `th=b99a2be82f76`)
- Corroborated in `raziel`: `ספר` (`153`×, `ord=1`, `[1197:1203]`), `בספר` (`19`×), `וספר` (`2`×).
- **Deduced Language Requirement:** Every constructive act operates simultaneously across three coupled modes (`בספר`, `וספר`, `וספור`).

### 1.3 Ordered Execution Pipeline (`חקק` → `חצב` → `שקל` → `צרף` → `המיר` → `וצר`)
- Attested verbatim in `yetzirah` `ord=20` (`pu=bae96353-6e26-43bc-8646-7cd1fc635103`, `sha=ef2a88e1c936`):
  `כ"ב אותיות יסוד, חקק"ן חצב"ן שקל"ן צרפ"ן והמירן וצר בהן נפש כל היציר וכל העתיד לצור`
  - `חקק"ן` (`[29:38]`, `th=7bd299120c0c`), `חקק` (`5`× `yetzirah`, `2`× `raziel`), `וחקק` (`6`× `raziel`), `חקוקות` (`7`× `raziel`, `1`× `yetzirah`)
  - `חצב"ן` (`[39:48]`, `th=074e5cca2da5`), `וחצב` (`5`× `yetzirah`, `5`× `raziel`), `חצבן` (`3`× `yetzirah`)
  - `שקל"ן` (`[49:58]`, `th=de0525320842`), `שקלן` (`1`× `yetzirah`), `שקלון` (`1`× `yetzirah`)
  - `צרפ"ן` (`[59:68]`, `th=35f98cf106f6`), `צרף` (`1`× `raziel`), `וצרף` (`1`× `yetzirah`), `מצטרפן` (`1`× `yetzirah`)
  - `והמירן` (`[69:81]`, `th=3f90e3c83c93`), `תמורת` (`8`× `yetzirah`), `תמורות` (`1`× `yetzirah`), `תמורה` (`1`× `raziel`)
  - `וצר` (`[82:88]`, `th=b95f27341a5a`, `13`× `yetzirah`, `7`× `raziel`), `יצר` (`11`× `raziel`, `1`× `yetzirah`)
- **Deduced Language Requirement:** Execution is an ordered pipeline over the `22` atomic tokens; `וצר` is the terminal constructor after the five prior transformations.

### 1.4 Bidirectional Pairing, Cyclic Involution & Collapse (`גלגל` & `שם אחד`)
- Exhaustive bidirectional pairing (`yetzirah` `ord=23`, `pu=2a52a5cc-456b-4e32-8ff2-018da426ebc0`): `א' עם כולן וכולן עם א', ב' עם כולן וכולן עם ב', חוזרות חלילה` → yields `231` (`רל"א`) gates (`ord=22`, `בגלגל`, `pu=4b160b67-511a-429a-84e6-26537bb096df`, `[41:51]`).
- Cyclic forward/backward rotation (`פנים ואחור`): `ענ"ג` ↔ `נג"ע` (`yetzirah` `ord=22`).
- Many-to-one terminal reduction: `ונמצא כל היצור יוצא בשם אחד` (`yetzirah` `ord=23`).
- Individual generator binding (`yetzirah` `ord=38`–`51`, `raziel` `ord=20`): `המליך` (`10`× `yetzirah`, `8`× `raziel`) + `וקשר` (`10`× `yetzirah`, `7`× `raziel`) + `כתר` (`10`× `yetzirah`, `14`× `raziel`) + `וצר` across the three registers.

### 1.5 Polarity, Mediation & Strict Cardinal Exclusion (`חמש כנגד חמש`, `מכריע`, `גבול_שלילה`, `שלילה_מוחלטת`)
- **Bilateral Parity (`שיווי_משקל` / `כנגד`):** `חמש כנגד חמש` (`yetzirah` `ord=3`, `pu=2d2841ef-a71a-42fa-876a-495d5bdfccd2`, `[63:85]`, `th=e1a75efb5fa8`); `כנגד` appears `2`× in `yetzirah` relations (`ord=43, 63`) and `88`× in `raziel` relations.
- **Ternary Mediation (`מכריע`):** `מכריע` (`7`× in `yetzirah`, `2`× in `raziel`), resolving opposing pairs (`אש` / `מים`, `כף זכות` / `כף חובה`, `3` vs `3` + `1` `מכריע ביניהם` at `yetzirah` `ord=65`).
- **Exact Cardinal Exclusion (`גבול_שלילה`):** `עשר ולא תשע` (`yetzirah` `ord=4`, `pu=3a615488-fa7d-47de-82f8-60321f7f15c6`, `[31:51]`, `th=d265ad9d3d27`) and `עשר ולא אחת עשרה` (`[53:82]`, `th=6345f3267580`).
- **Null/Restraint Operator (`שלילה_מוחלטת`):** `בלימה` (`8`× `yetzirah`, `4`× `raziel`) and `בלי מה` (`1`× `yetzirah`, `2`× `raziel`).
- **Dual-State Inversion (`תמורת`):** `7` `כפולות` paired with `7` explicit `תמורות` (`yetzirah` `ord=42`, `pu=316b3960-cce4-41ea-8cdf-9b32078ce781`).
- **Hierarchical Dependency (`על`):** `אחד על גבי שלש, ושלש על גבי שבעה, ושבעה על גבי שנים עשר, וכולן אדוקים זה בזה` (`yetzirah` `ord=66`, `pu=c040abe1-7c03-4bc3-83a4-4706fc2c239f`, `[7:11]`, `[36:40]`, `[69:73]`).

---

## 2. Part II — Downstream Engineering Architectural Models (Distributed Ledger & Execution Architecture)

*Note: The primitives below represent downstream engineering architectural models mapped onto corpus structures; they are explicitly distinguished from the strict textual deductions of Part I.*

### 2.1 Layer 0 — Physical Substrate, Directional Bounds & Topology
- **Non-Erasable Inscription Substrate:** `חקק` (`yetzirah` `5`×, `raziel` `2`×; `חקוקות` `7`× `raziel`, `1`× `yetzirah`), `ספיר` (`6`× `raziel`, `ord=50`, `pu=94abbf69-d724-4952-8a9c-86d2d2f8a14a`, `[235:243]`).
- **6-Extremity Permutation Seal (`יה"ו`):** `yetzirah` `ord=13` (`pu=c8b26351-c04f-4cde-8805-a9a037f16b3e`, `sha=ff24d2369494`) selects `3` letters from `פשוטות`, fixes them in `יה"ו`, and seals `שש קצוות` with the `6` (`3!`) permutations (`יה"ו`, `יו"ה`, `ה"ו`/`הי"ו`, `הו"י`, `ו"ה`/`וי"ה`, `וה"י`).
- **Center-Bearing Topology (`באמצע` & `היכל הקדש`):** `באמצע` (`yetzirah` `ord=3`, `41`), `היכל הקדש מכוון באמצע, והוא נושא את כולן` (`ord=41`, `pu=396f1d60-4234-46d7-8ba1-d42b6b82cbfa`).
- **Spatial Partition & Containment Relators (`raziel` + `yetzirah`):**
  - `בין` (`3`× `yetzirah`, `97`× `raziel`): `12` `גבולי אלכסון` (`yetzirah` `ord=54`, `pu=de5d72b7-4f05-4295-8848-2f668a459060`, `[80:86]`) separating `בין רוח לרוח`.
  - `סביב` (`28`× `raziel`) and `בתוך` (`25`× `raziel`).

### 2.2 Layer 1 — Integrity Verification, Custody Lineage, Covenant & Sealing
- **Anti-Corruption & Collation Protocol (`raziel` `ord=1`, `pu=67225114-6b04-492f-807f-62d05ef94aae`):**
  - Failure condition: `העתקה` (`2`×) producing `טעות` (`2`×, `[253:261]`: `בא טעות אחר טעות עד שהיה הטעות מרובה על העיקר`).
  - Verification rule: `מוגה` (`2`×, `[478:486]`) via multi-witness cross-comparison (`להלוות לי שני ספרים ממדינות אחרים וראיתי בהם ששלי היה אב לכולם וכולם נעתקו מספר שלי`).
- **Custody Transmission Chain (`מסר` / `קבל`):** `קבל` (`4`× `raziel`), `שקבל` (`2`× `raziel`, `ord=1`, `[786:794]`), `מקובל` (`2`× `raziel`), `מסר` (`1`× `raziel`, `ord=104`, `[1242:1248]`).
- **Covenant Anchor (`ברית`):** `6` `invariant` rows in `yetzirah` (`ord=8`, `pu=7755ce49-619f-4c8a-851f-9a1481fc3edf`, `[197:205]`; `ord=67`, `pu=4d6be6f9-595c-449e-85bb-bc3569bfa45c`, `5`×), `13` `invariant` rows in `raziel`; paired with `כרת` (`2`× `yetzirah`, `1`× `raziel`), `נכרת` (`1`× `yetzirah`), `ברית יחיד` (`ord=3`), `ברית מילה` / `ברית לשון` (`ord=67`).
- **Sealing & Finality (`חתם` / `חותם` / `חתימה`):**
  - `yetzirah`: `חתם` (`6`×), `וחתמו` (`4`×), `וחתם` (`2`×), `וקדוש שמו` (`2`× `invariant`).
  - `raziel`: `חותם` (`9`×), `חתום` (`7`×), `וחתם` (`4`×), `חתם` (`4`×), `ונחתם` (`2`×), `וחתמו` (`1`×), `נחתם` (`1`×), `ברוך שם כבוד מלכותו` (`2`× `invariant`), `אמן סלה` (`2`× `invariant`) — total `4` `חתימה` rows.

### 2.3 Layer 2 — Tripartite Witness Registers & Rotational Settlement
- **Three Independent Witness Registers (`עדים נאמנים שלשה הם`):** `עדים` (`2`× `yetzirah` `ord=59`, `pu=65bac4b7-6632-4d9a-873f-05ec8b93558e`, `[0:8]`) over:
  - `עולם` / `בעולם` (`18`× `yetzirah`, `73`× `raziel`)
  - `שנה` / `בשנה` (`16`× `yetzirah`, `40`× `raziel`)
  - `נפש` / `בנפש` (`18`× `yetzirah`, `20`× `raziel`)
  - Each witness stands independently (`וכל אחד ואחד לבדו עומד`) and attests invariant unity (`ומעידין על האל כי הוא אחד ואין לו שני`).
- **Register Governors (`yetzirah` `ord=62`, `63`):** `תלי` (in `בעולם`), `גלגל` (in `בשנה`), `לב` (in `בנפש`), mutually coupled (`מקצת אלה מצטרפן עם אלה ואלו תמורת אלו, אלו כנגד אלו, ואם אין אלו אין אלו`).
- **Rotational Gate Settlement:** `22` `אותיות` on `גלגל` (`231` `רל"א` gates) turning `פנים ואחור`, bounded by `ענ"ג` / `נג"ע`, reducing to `שם אחד` (`yetzirah` `ord=22, 23`).

---

## 3. Formalization Targets for `@discrete-math` (Lean 4) & Open Lacunae

### 3.1 Minimal Lean 4 Target Structures (Deduced, Zero External Imports)
1. **Carrier & Partition Theorem:** `Atom22` partitioned into `3 + 7 + 12`, `Reg10` with strict cardinal exclusion (`≠ 9 ∧ ≠ 11`).
2. **Pairwise Gate Graph:** `K_22` edge space of size `C(22, 2) = 231` (`רל"א`) with bidirectional involution (`פנים ואחור`).
3. **Permutation Seal Group:** `S_3` (`|S_3| = 6`) acting on `3`-letter seal `יה"ו` over `6` extremities + `1` center (`באמצע`).
4. **Ordered Pipeline Relation:** `חקק → חצב → שקל → צרף → המיר → וצר`, plus `1 > 3 > 7 > 12` dependency stack (`אדוקים`).
5. **Tripartite Witness & Multi-Copy Collation Invariant:** `3` independent witness registers (`עולם`, `שנה`, `נפש`) + `raziel` `מוגה` multi-source equality check against `טעות`.

### 3.2 Surface-Text Lacunae (Not Specified by Corpus)
- `32` (`שלשים ושתים`) paths are named in `yetzirah` `ord=1` only; never enumerated individually in the short recension.
- Reverse product of `חזר גלגל פנים ואחור` beyond `ענ"ג` / `נג"ע` is not enumerated.
- `שם אחד` reduction has no specified output bit-length, collision bound, or inverse function.
- Exact `ו:ה` textual variants in `yetzirah` `ord=13` (`ה"ו` vs `הי"ו`, `ו"ה` vs `וי"ה`) require preservation as raw variants rather than silent normalization.
