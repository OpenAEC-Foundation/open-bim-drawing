# IFC preparation provenance

OCS pin f50150bf4bda58d18b9e7376ae480d23ede67721; own IFC2PLAN introduction 58efbca8aa50391314f98a8d1454a8cc3b6723da by Bjorn Fidder. Exact selected loader/helper comparison differs only in function visibility, a storey GlobalId field read, and SHA256 hex formatting. The base substantive function bodies are byte-identical after those three explicitly checked differences. Reuse user-owned original bodies under the existing additional LGPL-3.0-or-later grant; implement metadata field access/hash formatting anew as specified rather than importing unrelated OCS utilities. New-path history contains the Hakan Seven move b15b759b1dfb0ddd191a5e978fd58fc2367db9e0. IFClite dependencies retain MPL notices.

Selected pinned bodies SHA256: d4735cf47c05cecb0733553203c1010814e8f5ee1cad9a06ebb68a0cfd2e5741
