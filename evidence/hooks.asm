
Dump of file evidence\package\desk_pet.exe

File Type: EXECUTABLE IMAGE

  000000014089ECA0: push        rsi
  000000014089ECA1: sub         rsp,20h
  000000014089ECA5: mov         rdx,rcx
  000000014089ECA8: mov         ecx,0Dh
  000000014089ECAD: xor         r8d,r8d
  000000014089ECB0: xor         r9d,r9d
  000000014089ECB3: call        0000000140A74E7A
  000000014089ECB8: test        rax,rax
  000000014089ECBB: je          000000014089ECCA
  000000014089ECBD: mov         esi,2
  000000014089ECC2: mov         eax,esi
  000000014089ECC4: add         rsp,20h
  000000014089ECC8: pop         rsi
  000000014089ECC9: ret
  000000014089ECCA: mov         esi,1
  000000014089ECCF: call        0000000140A74E62
  000000014089ECD4: mov         edx,eax
  000000014089ECD6: mov         eax,esi
  000000014089ECD8: add         rsp,20h
  000000014089ECDC: pop         rsi
  000000014089ECDD: ret
  000000014089ECDE: int         3
  000000014089ECDF: int         3
  000000014089ECE0: push        rsi
  000000014089ECE1: sub         rsp,20h
  000000014089ECE5: mov         rdx,rcx
  000000014089ECE8: xor         esi,esi
  000000014089ECEA: mov         ecx,0Eh
  000000014089ECEF: xor         r8d,r8d
  000000014089ECF2: xor         r9d,r9d
  000000014089ECF5: call        0000000140A74E7A
  000000014089ECFA: test        rax,rax
  000000014089ECFD: je          000000014089ED0C
  000000014089ECFF: mov         esi,2
  000000014089ED04: mov         eax,esi
  000000014089ED06: add         rsp,20h
  000000014089ED0A: pop         rsi
  000000014089ED0B: ret
  000000014089ED0C: call        0000000140A74E62
  000000014089ED11: mov         edx,eax
  000000014089ED13: mov         eax,esi
  000000014089ED15: add         rsp,20h
  000000014089ED19: pop         rsi

  Summary

      AA2000 .text

Dump of file evidence\package\desk_pet.exe

File Type: EXECUTABLE IMAGE

  0000000140A74E7A: jmp         qword ptr [0000000140AA3938h]

  Summary

      AA2000 .text
