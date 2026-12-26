# Attributions and Third-Party Notices

dssrustlib is distributed under the dual license in [LICENSE](LICENSE). This
file records the upstream projects, authors, and third-party notices for code
and data adapted into this repository. It does not change the license of any
individual crate or third-party component.

## Upstream library origin

Many crates in this repository are Rust adaptations of packages from the Odin
core and vendor libraries, including the archive, compression, crypto,
encoding, image, math, text, terminal, system, and time crates, plus the SDL3
bindings and the memory/data-structure helpers. Those portions are derived from
Odin and are used under the Odin license:

```
Copyright (c) 2016-2025 Ginger Bill. All rights reserved.

This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
```

Odin core contributors include Ginger Bill, Jeroen van Rijn, zhibog, Feoramund,
Tetralux, Colin Davidson, Christiano Haesbaert, Yuki2, and other Odin
contributors. Their contributions are distributed under the Odin license above.
The SDL3 bindings in `graphics/sdl3` carry their own license below.

## Third-party components with dedicated notice files

The following components have full license/notice texts stored alongside their
crates. Those files are part of these attributions and should be distributed
with copies of the corresponding crates.

| Component | Copyright / author | License | Notice file(s) |
|---|---|---|---|
| zlib / zlib-ng | Jean-loup Gailly and Mark Adler | zlib | `compression/deflate/LICENSE-zlib-ng.md`, `compression/gzip/LICENSE-zlib-ng.md`, `compression/zlib/LICENSE-zlib-ng.md` |
| libbzip2 | Julian R Seward | bzip2 | `compression/bzip2/LICENSE-libbzip2` |
| TLSF | Matthew Conte | BSD-3-Clause | `data/tlsf/LICENSE` |
| shoco | Christian Schramm; Odin adaptation copyright Ginger Bill | MIT; BSD-3-Clause for the adaptation | `compression/shoco/assets/Shoco/LICENSE` (BSD-3-Clause notice) |
| SDL, SDL_image, SDL_mixer, SDL_net, SDL_ttf | Sam Lantinga and contributors | zlib | `graphics/sdl3/LICENSE.txt`, `graphics/sdl3/licenses/LICENSE.SDL_image.txt`, `graphics/sdl3/licenses/LICENSE.SDL_mixer.txt`, `graphics/sdl3/licenses/LICENSE.SDL_net.txt`, `graphics/sdl3/licenses/LICENSE.SDL_ttf.txt` |
| W3C `unicode.xml` entity table | David Carlisle, 1999-2025 | W3C Software Notice and License | `encoding/entity/LICENSE_table.md` |

The shoco original is Copyright (c) 2014 Christian Schramm and licensed under
the MIT License, reproduced here:

```
The MIT License (MIT)

Copyright (c) 2014 Christian Schramm <christian.h.m.schramm@gmail.com>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

## Additional embedded components

### BearSSL / Thomas Pornin

The bitsliced AES `ct64` core and RSA operations in `crypto/aes`, `crypto/rsa`,
`crypto/aead`, `crypto/aegis`, `crypto/deoxysii`, `crypto/tls`,
`archive/zip`, and `archive/sevenz` are derived from BearSSL code by Thomas
Pornin:

```
Copyright (c) 2016-2018 Thomas Pornin <pornin@bolet.org> All rights reserved.
Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:
1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.
THIS SOFTWARE IS PROVIDED BY THE AUTHORS "AS IS" AND ANY EXPRESS OR IMPLIED
WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO
EVENT SHALL THE AUTHORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS;
OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR
OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED
OF THE POSSIBILITY OF SUCH DAMAGE.
```

### fiat-crypto

The field arithmetic in `crypto/poly1305`, `crypto/chacha20poly1305`,
`crypto/aead`, `crypto/aegis`, `crypto/deoxysii`, `crypto/noise`, `crypto/tls`,
`crypto/x25519`, `crypto/x448`, `crypto/ed25519`, `crypto/ecdh`, and
`crypto/ecdsa` is derived from fiat-crypto generated field code:

```
The BSD 1-Clause License (BSD-1-Clause)
Copyright (c) 2015-2020 the fiat-crypto authors (see the AUTHORS file)
All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:
1. Redistributions of source code must retain the above copyright notice,
   this list of conditions and the following disclaimer.
THIS SOFTWARE IS PROVIDED BY THE fiat-crypto authors "AS IS" AND ANY EXPRESS
OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO
EVENT SHALL Berkeley Software Design, Inc. BE LIABLE FOR ANY DIRECT,
INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES.
```

### google/btree

`data/btree` is adapted from [google/btree](https://github.com/google/btree),
Copyright Google Inc., licensed under the Apache License, Version 2.0. The full
Apache License text is included below.

### stb

`graphics/dxt` (from `stb_dxt.h`), `math/rect_pack` (from `stb_rect_pack.h`),
and `text/textedit` (from `stb_textedit.h`) are adapted from Sean Barrett's stb
libraries, available under the MIT License or the Unlicense (public domain), at
your option. The full MIT License and Unlicense texts are in [LICENSE](LICENSE).

### LZ4 and lz4ultra

`compression/lz4` and inlined LZ4 codecs are based on the LZ4 format and
reference library by Yann Collet, Copyright (c) 2011-2020 Yann Collet, licensed
under the BSD 2-Clause License:

```
LZ4 Library
Copyright (c) 2011-2020, Yann Collet
All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

The optimal parser's sequence-joining heuristic is inspired by lz4ultra by
Emmanuel Marty, Copyright (C) 2019 Emmanuel Marty, licensed under the zlib
License:

```
The zlib License

Copyright (C) 2019 Emmanuel Marty

This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
```

### Cephes Math Library

`math/cmplx` derives complex elementary functions from the Cephes Math Library:

```
The original C code and the constants below are from
http://netlib.sandia.gov/cephes/c9x-complex/clog.c.
Cephes Math Library Release 2.8: June, 2000
Copyright 1984, 1987, 1989, 1992, 2000 by Stephen L. Moshier

The Cephes readme says: some software in this archive may be from the book
Methods and Programs for Mathematical Functions (Prentice-Hall or Simon &
Schuster International, 1989) or from the Cephes Mathematical Library, a
commercial product. In either event, it is copyrighted by the author. What you
see here may be used freely but it comes with no support or guarantee.

Stephen L. Moshier
moshier@na-net.ornl.gov
```

### Unicode data

`text/unicode` contains generated tables derived from the Unicode Character
Database (UnicodeData.txt, PropList.txt, and Unicode 15.1.0 property data),
distributed under the Unicode License v3:

```
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright (c) 1991-2026 Unicode, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy of
data files and any associated documentation (the "Data Files") or software and
any associated documentation (the "Software") to deal in the Data Files or
Software without restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, and/or sell copies of the Data Files
or Software, and to permit persons to whom the Data Files or Software are
furnished to do so, provided that either (a) this copyright and permission
notice appear with all copies of the Data Files or Software, or (b) this
copyright and permission notice appear in associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF THIRD
PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE BE
LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES, OR ANY
DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN
CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall not
be used in advertising or otherwise to promote the sale, use or other dealings
in these Data Files or Software without prior written authorization of the
copyright holder.
```

### Public-domain and specification attributions

The following components are public-domain works, or are specifications/formats
implemented from public documentation:

- **LZMA SDK / 7-Zip / PPMd** — Igor Pavlov's LZMA SDK and 7-Zip code are placed
  in the public domain. PPMd var.H and var.I are based on Dmitry Shkarin's
  public-domain PPMd implementations (2001/2002), and var.I's range coder is
  Dmitry Subbotin's public-domain carryless range coder (1999).
- **libTomMath** — `math/big` originated as an adaptation of libTomMath, which
  is in the public domain.
- **Thomas R. Nicely primality code** — public-domain code copyright (C) 2016
  Thomas R. Nicely, released into the public domain by the author.
- **XZ format and lzip format** — the XZ file format specification from the
  Tukaani project (Lasse Collin) and the lzip format documentation by Antonio
  Diaz Diaz are public specifications; the implementations here are independent
  safe-Rust implementations following those documents.
- **BNG format** — the BNG specification and reference code by Sam H. Smith are
  released under the Unlicense.
- **OpenSimplex2** — the OpenSimplex2 algorithm by Kurt Spencer (KdotJPG) is
  released under CC0 1.0; the Odin adaptation is copyright 2022 Yuki2.
- **AHEasing** — easing curves in `math/ease` are based on AHEasing by Warren
  Moore.
- **PCG / xoshiro / xoroshiro** — the PCG64 generator follows Melissa O'Neill's
  PCG family; xoshiro/xoroshiro generators are by David Blackman and
  Sebastiano Vigna. The ChaCha8Rand construction follows the ChaCha8-based
  design by the Go authors.
- **xxHash / MurmurHash / CRC-64-XZ** — xxHash by Yann Collet (BSD-2-Clause),
  MurmurHash3 by Austin Appleby (public domain), and the CRC-64-XZ algorithm
  from Mark Adler's implementation (zlib License).
- **UAX / Unicode properties** — Unicode character names, properties, grapheme
  break, and East Asian width data are from the Unicode Character Database
  covered by the Unicode License v3 above.
- **hwzip** — the legacy ZIP decoders were fuzzed against Hans Wennborg's
  public-domain hwzip implementation.

## Apache License 2.0 (google/btree)


                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
