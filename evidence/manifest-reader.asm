
Dump of file evidence\package\desk_pet.exe

File Type: EXECUTABLE IMAGE

  000000014031DDD0: push        rbp
  000000014031DDD1: push        r15
  000000014031DDD3: push        r14
  000000014031DDD5: push        r13
  000000014031DDD7: push        r12
  000000014031DDD9: push        rsi
  000000014031DDDA: push        rdi
  000000014031DDDB: push        rbx
  000000014031DDDC: sub         rsp,5E8h
  000000014031DDE3: lea         rbp,[rsp+0000000000000080h]
  000000014031DDEB: movapd      xmmword ptr [rbp+0000000000000550h],xmm8
  000000014031DDF4: movapd      xmmword ptr [rbp+0000000000000540h],xmm7
  000000014031DDFC: movapd      xmmword ptr [rbp+0000000000000530h],xmm6
  000000014031DE04: mov         qword ptr [rbp+0000000000000528h],0FFFFFFFFFFFFFFFEh
  000000014031DE0F: mov         rdi,r8
  000000014031DE12: mov         r12,rdx
  000000014031DE15: mov         rsi,rcx
  000000014031DE18: mov         qword ptr [rsp+20h],8
  000000014031DE21: lea         rbx,[0000000141F0DDEAh]
  000000014031DE28: lea         rcx,[rbp+00000000000001C0h]
  000000014031DE2F: mov         r9,rbx
  000000014031DE32: call        0000000140A33980
  000000014031DE37: nop
  000000014031DE38: mov         qword ptr [rsp+20h],0Ah
  000000014031DE41: lea         r15,[0000000141F0D8A7h]
  000000014031DE48: lea         rcx,[rbp+0000000000000200h]
  000000014031DE4F: mov         rdx,r12
  000000014031DE52: mov         r8,rdi
  000000014031DE55: mov         r9,r15
  000000014031DE58: call        0000000140A33980
  000000014031DE5D: nop
  000000014031DE5E: mov         qword ptr [rsp+20h],9
  000000014031DE67: lea         r14,[0000000141F0D89Eh]
  000000014031DE6E: lea         rcx,[rbp+00000000000001E0h]
  000000014031DE75: mov         rdx,r12
  000000014031DE78: mov         r8,rdi
  000000014031DE7B: mov         r9,r14
  000000014031DE7E: call        0000000140A33980
  000000014031DE83: nop
  000000014031DE84: mov         rdi,qword ptr [rbp+00000000000001C8h]
  000000014031DE8B: mov         r13,qword ptr [rbp+00000000000001D0h]
  000000014031DE92: mov         qword ptr [rsp+20h],rbx
  000000014031DE97: mov         qword ptr [rsp+28h],8
  000000014031DEA0: lea         rcx,[rbp+0000000000000280h]
  000000014031DEA7: mov         r9d,100000h
  000000014031DEAD: mov         rdx,rdi
  000000014031DEB0: mov         r8,r13
  000000014031DEB3: call        000000014031CD90
  000000014031DEB8: nop
  000000014031DEB9: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031DEC1: jne         000000014031DF49
  000000014031DEC7: mov         rbx,qword ptr [rbp+0000000000000208h]
  000000014031DECE: mov         r12,qword ptr [rbp+0000000000000210h]
  000000014031DED5: mov         qword ptr [rsp+20h],r15
  000000014031DEDA: mov         qword ptr [rsp+28h],0Ah
  000000014031DEE3: lea         rcx,[rbp+0000000000000280h]
  000000014031DEEA: mov         r9d,0A00000h
  000000014031DEF0: mov         rdx,rbx
  000000014031DEF3: mov         r8,r12
  000000014031DEF6: call        000000014031CD90
  000000014031DEFB: nop
  000000014031DEFC: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031DF04: jne         000000014031DF49
  000000014031DF06: mov         rdx,qword ptr [rbp+00000000000001E8h]
  000000014031DF0D: mov         r15,qword ptr [rbp+00000000000001F0h]
  000000014031DF14: mov         qword ptr [rsp+20h],r14
  000000014031DF19: mov         qword ptr [rsp+28h],9
  000000014031DF22: lea         rcx,[rbp+0000000000000280h]
  000000014031DF29: mov         r9d,0BE00000h
  000000014031DF2F: mov         r14,rdx
  000000014031DF32: mov         r8,r15
  000000014031DF35: call        000000014031CD90
  000000014031DF3A: nop
  000000014031DF3B: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031DF43: je          000000014031DFEB
  000000014031DF49: mov         rax,qword ptr [rbp+0000000000000290h]
  000000014031DF50: mov         qword ptr [rsi+18h],rax
  000000014031DF54: movupd      xmm0,xmmword ptr [rbp+0000000000000280h]
  000000014031DF5C: movupd      xmmword ptr [rsi+8],xmm0
  000000014031DF61: mov         qword ptr [rsi],0FFFFFFFFFFFFFFFFh
  000000014031DF68: mov         rdx,qword ptr [rbp+00000000000001E0h]
  000000014031DF6F: test        rdx,rdx
  000000014031DF72: je          000000014031DF86
  000000014031DF74: mov         rcx,qword ptr [rbp+00000000000001E8h]
  000000014031DF7B: mov         r8d,1
  000000014031DF81: call        0000000140001090
  000000014031DF86: mov         rdx,qword ptr [rbp+0000000000000200h]
  000000014031DF8D: test        rdx,rdx
  000000014031DF90: je          000000014031DFA4
  000000014031DF92: mov         rcx,qword ptr [rbp+0000000000000208h]
  000000014031DF99: mov         r8d,1
  000000014031DF9F: call        0000000140001090
  000000014031DFA4: mov         rdx,qword ptr [rbp+00000000000001C0h]
  000000014031DFAB: test        rdx,rdx
  000000014031DFAE: je          000000014031DFBE
  000000014031DFB0: mov         r8d,1
  000000014031DFB6: mov         rcx,rdi
  000000014031DFB9: call        0000000140001090
  000000014031DFBE: mov         rax,rsi
  000000014031DFC1: movaps      xmm6,xmmword ptr [rbp+0000000000000530h]
  000000014031DFC8: movaps      xmm7,xmmword ptr [rbp+0000000000000540h]
  000000014031DFCF: movaps      xmm8,xmmword ptr [rbp+0000000000000550h]
  000000014031DFD7: add         rsp,5E8h
  000000014031DFDE: pop         rbx
  000000014031DFDF: pop         rdi
  000000014031DFE0: pop         rsi
  000000014031DFE1: pop         r12
  000000014031DFE3: pop         r13
  000000014031DFE5: pop         r14
  000000014031DFE7: pop         r15
  000000014031DFE9: pop         rbp
  000000014031DFEA: ret
  000000014031DFEB: lea         rcx,[rbp+0000000000000480h]
  000000014031DFF2: mov         rdx,rdi
  000000014031DFF5: mov         r8,r13
  000000014031DFF8: call        0000000140A4B810
  000000014031DFFD: nop
  000000014031DFFE: mov         rax,qword ptr [rbp+0000000000000480h]
  000000014031E005: mov         rdx,qword ptr [rbp+0000000000000488h]
  000000014031E00C: cmp         rax,0FFFFFFFFFFFFFFFFh
  000000014031E010: je          000000014031E124
  000000014031E016: mov         qword ptr [rbp+0000000000000518h],rax
  000000014031E01D: mov         rax,qword ptr [rbp+0000000000000490h]
  000000014031E024: mov         qword ptr [rbp+0000000000000508h],rdx
  000000014031E02B: mov         qword ptr [rbp+0000000000000410h],rdx
  000000014031E032: mov         qword ptr [rbp+0000000000000418h],rax
  000000014031E039: xorpd       xmm0,xmm0
  000000014031E03D: movupd      xmmword ptr [rbp+0000000000000420h],xmm0
  000000014031E045: lea         rcx,[rbp+0000000000000280h]
  000000014031E04C: lea         rdx,[rbp+0000000000000410h]
  000000014031E053: call        0000000140013A60
  000000014031E058: nop
  000000014031E059: mov         r13,qword ptr [rbp+0000000000000280h]
  000000014031E060: cmp         r13,0FFFFFFFFFFFFFFFFh
  000000014031E064: je          000000014031E1CB
  000000014031E06A: lea         rcx,[rbp+0000000000000288h]
  000000014031E071: mov         rax,qword ptr [rcx+10h]
  000000014031E075: mov         qword ptr [rbp+0000000000000500h],rax
  000000014031E07C: movups      xmm0,xmmword ptr [rcx]
  000000014031E07F: movaps      xmmword ptr [rbp+00000000000004F0h],xmm0
  000000014031E086: lea         rdx,[rbp+00000000000002A0h]
  000000014031E08D: lea         rcx,[rbp+58h]
  000000014031E091: mov         r8d,150h
  000000014031E097: call        0000000140A7B220
  000000014031E09C: mov         rax,qword ptr [rbp+0000000000000500h]
  000000014031E0A3: mov         qword ptr [rbp+0000000000000400h],rax
  000000014031E0AA: movapd      xmm0,xmmword ptr [rbp+00000000000004F0h]
  000000014031E0B2: movapd      xmmword ptr [rbp+00000000000003F0h],xmm0
  000000014031E0BA: movupd      xmmword ptr [rbp+40h],xmm0
  000000014031E0BF: mov         qword ptr [rbp+50h],rax
  000000014031E0C3: mov         qword ptr [rbp+38h],r13
  000000014031E0C7: mov         rdx,qword ptr [rbp+0000000000000518h]
  000000014031E0CE: test        rdx,rdx
  000000014031E0D1: je          000000014031E0E5
  000000014031E0D3: mov         r8d,1
  000000014031E0D9: mov         rcx,qword ptr [rbp+0000000000000508h]
  000000014031E0E0: call        0000000140001090
  000000014031E0E5: cmp         dword ptr [rbp+00000000000001A0h],1
  000000014031E0EC: jne         000000014031E234
  000000014031E0F2: mov         rcx,qword ptr [rbp+48h]
  000000014031E0F6: lea         rax,[rcx-41h]
  000000014031E0FA: cmp         rax,0FFFFFFFFFFFFFFC0h
  000000014031E0FE: jb          000000014031E18B
  000000014031E104: mov         rax,qword ptr [rbp+40h]
  000000014031E108: cmp         byte ptr [rax],2Dh
  000000014031E10B: je          000000014031E18B
  000000014031E10D: cmp         byte ptr [rax+rcx-1],2Dh
  000000014031E112: je          000000014031E18B
  000000014031E114: test        rcx,rcx
  000000014031E117: je          000000014031E2E1
  000000014031E11D: xor         edx,edx
  000000014031E11F: xor         r8d,r8d
  000000014031E122: jmp         000000014031E15A
  000000014031E124: lea         rcx,[rbp+0000000000000410h]
  000000014031E12B: call        0000000140316880
  000000014031E130: nop
  000000014031E131: movupd      xmm0,xmmword ptr [rbp+0000000000000410h]
  000000014031E139: mov         rax,qword ptr [rbp+0000000000000420h]
  000000014031E140: movupd      xmmword ptr [rsi+8],xmm0
  000000014031E145: mov         qword ptr [rsi+18h],rax
  000000014031E149: jmp         000000014031DF61
  000000014031E14E: inc         rdx
  000000014031E151: cmp         rcx,rdx
  000000014031E154: je          000000014031E2B7
  000000014031E15A: mov         r10d,r8d
  000000014031E15D: movzx       r9d,byte ptr [rax+rdx]
  000000014031E162: cmp         r9b,2Dh
  000000014031E166: sete        r8b
  000000014031E16A: setne       r11b
  000000014031E16E: or          r11b,r10b
  000000014031E171: test        r11b,1
  000000014031E175: je          000000014031E14E
  000000014031E177: lea         r10d,[r9-7Bh]
  000000014031E17B: cmp         r10b,0E5h
  000000014031E17F: ja          000000014031E14E
  000000014031E181: add         r9b,0C6h
  000000014031E185: cmp         r9b,0F6h
  000000014031E189: jae         000000014031E14E
  000000014031E18B: lea         rax,[rbp+38h]
  000000014031E18F: mov         qword ptr [rbp+0000000000000280h],rax
  000000014031E196: lea         rax,[0000000140053740h]
  000000014031E19D: mov         qword ptr [rbp+0000000000000288h],rax
  000000014031E1A4: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E1AB: lea         rdx,[0000000141F0D88Bh]
  000000014031E1B2: lea         rcx,[rbp+0000000000000480h]
  000000014031E1B9: lea         r8,[rbp+0000000000000280h]
  000000014031E1C0: call        0000000140A59E40
  000000014031E1C5: nop
  000000014031E1C6: jmp         000000014031E272
  000000014031E1CB: mov         rdx,qword ptr [rbp+0000000000000288h]
  000000014031E1D2: lea         rcx,[rbp+0000000000000410h]
  000000014031E1D9: call        0000000140316BA0
  000000014031E1DE: nop
  000000014031E1DF: mov         rax,qword ptr [rbp+0000000000000420h]
  000000014031E1E6: movupd      xmm0,xmmword ptr [rbp+0000000000000410h]
  000000014031E1EE: movapd      xmmword ptr [rbp+00000000000003F0h],xmm0
  000000014031E1F6: mov         qword ptr [rbp+0000000000000400h],rax
  000000014031E1FD: mov         qword ptr [rsi+18h],rax
  000000014031E201: movupd      xmmword ptr [rsi+8],xmm0
  000000014031E206: mov         qword ptr [rsi],0FFFFFFFFFFFFFFFFh
  000000014031E20D: mov         rdx,qword ptr [rbp+0000000000000518h]
  000000014031E214: test        rdx,rdx
  000000014031E217: je          000000014031DF68
  000000014031E21D: mov         r8d,1
  000000014031E223: mov         rcx,qword ptr [rbp+0000000000000508h]
  000000014031E22A: call        0000000140001090
  000000014031E22F: jmp         000000014031DF68
  000000014031E234: lea         rax,[rbp+00000000000001A0h]
  000000014031E23B: mov         qword ptr [rbp+0000000000000280h],rax
  000000014031E242: lea         rax,[0000000140A66AD0h]
  000000014031E249: mov         qword ptr [rbp+0000000000000288h],rax
  000000014031E250: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E257: lea         rdx,[0000000141F0DC3Fh]
  000000014031E25E: lea         rcx,[rbp+0000000000000480h]
  000000014031E265: lea         r8,[rbp+0000000000000280h]
  000000014031E26C: call        0000000140A59E40
  000000014031E271: nop
  000000014031E272: cmp         qword ptr [rbp+0000000000000480h],0FFFFFFFFFFFFFFFFh
  000000014031E27A: je          000000014031E3DE
  000000014031E280: mov         rax,qword ptr [rbp+0000000000000490h]
  000000014031E287: mov         qword ptr [rsi+18h],rax
  000000014031E28B: mov         rax,qword ptr [rbp+0000000000000480h]
  000000014031E292: mov         qword ptr [rsi+8],rax
  000000014031E296: mov         rax,qword ptr [rbp+0000000000000488h]
  000000014031E29D: mov         qword ptr [rsi+10h],rax
  000000014031E2A1: mov         qword ptr [rsi],0FFFFFFFFFFFFFFFFh
  000000014031E2A8: lea         rcx,[rbp+38h]
  000000014031E2AC: call        00000001402E66B0
  000000014031E2B1: nop
  000000014031E2B2: jmp         000000014031DF68
  000000014031E2B7: cmp         rcx,0Dh
  000000014031E2BB: jne         000000014031E2E1
  000000014031E2BD: mov         rcx,61722D6968636F6Dh
  000000014031E2C7: xor         rcx,qword ptr [rax]
  000000014031E2CA: mov         rdx,6C6C6F646761722Dh
  000000014031E2D4: xor         rdx,qword ptr [rax+5]
  000000014031E2D8: or          rdx,rcx
  000000014031E2DB: je          000000014031E8BA
  000000014031E2E1: mov         rdx,qword ptr [rbp+58h]
  000000014031E2E5: mov         r8,qword ptr [rbp+60h]
  000000014031E2E9: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E2F0: lea         rax,[0000000141F0C467h]
  000000014031E2F7: mov         qword ptr [rsp+20h],rax
  000000014031E2FC: mov         qword ptr [rsp+28h],4
  000000014031E305: lea         rcx,[rbp+0000000000000280h]
  000000014031E30C: mov         r9d,50h
  000000014031E312: call        000000014031BBC0
  000000014031E317: nop
  000000014031E318: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031E320: jne         000000014031E3B2
  000000014031E326: mov         rdx,qword ptr [rbp+70h]
  000000014031E32A: mov         r8,qword ptr [rbp+78h]
  000000014031E32E: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E335: lea         rax,[0000000141F0C46Bh]
  000000014031E33C: mov         qword ptr [rsp+20h],rax
  000000014031E341: mov         qword ptr [rsp+28h],6
  000000014031E34A: lea         rcx,[rbp+0000000000000280h]
  000000014031E351: mov         r9d,78h
  000000014031E357: call        000000014031BBC0
  000000014031E35C: nop
  000000014031E35D: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031E365: jne         000000014031E3B2
  000000014031E367: mov         rdx,qword ptr [rbp+0000000000000088h]
  000000014031E36E: mov         r8,qword ptr [rbp+0000000000000090h]
  000000014031E375: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E37C: lea         rax,[0000000141F0C471h]
  000000014031E383: mov         qword ptr [rsp+20h],rax
  000000014031E388: mov         qword ptr [rsp+28h],7
  000000014031E391: lea         rcx,[rbp+0000000000000280h]
  000000014031E398: mov         r9d,78h
  000000014031E39E: call        000000014031BBC0
  000000014031E3A3: nop
  000000014031E3A4: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031E3AC: je          000000014031E989
  000000014031E3B2: mov         rax,qword ptr [rbp+0000000000000290h]
  000000014031E3B9: mov         qword ptr [rbp+0000000000000490h],rax
  000000014031E3C0: movupd      xmm0,xmmword ptr [rbp+0000000000000280h]
  000000014031E3C8: movapd      xmmword ptr [rbp+0000000000000480h],xmm0
  000000014031E3D0: cmp         qword ptr [rbp+0000000000000480h],0FFFFFFFFFFFFFFFFh
  000000014031E3D8: jne         000000014031E280
  000000014031E3DE: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E3E5: lea         rcx,[rbp+0000000000000480h]
  000000014031E3EC: mov         rdx,rbx
  000000014031E3EF: mov         r8,r12
  000000014031E3F2: call        0000000140A4B810
  000000014031E3F7: nop
  000000014031E3F8: mov         rax,qword ptr [rbp+0000000000000480h]
  000000014031E3FF: mov         rdx,qword ptr [rbp+0000000000000488h]
  000000014031E406: cmp         rax,0FFFFFFFFFFFFFFFFh
  000000014031E40A: je          000000014031E4C9
  000000014031E410: mov         qword ptr [rbp+0000000000000518h],rax
  000000014031E417: mov         rax,qword ptr [rbp+0000000000000490h]
  000000014031E41E: mov         qword ptr [rbp+0000000000000508h],rdx
  000000014031E425: mov         qword ptr [rbp+0000000000000280h],rdx
  000000014031E42C: mov         qword ptr [rbp+0000000000000288h],rax
  000000014031E433: xorpd       xmm0,xmm0
  000000014031E437: movupd      xmmword ptr [rbp+0000000000000290h],xmm0
  000000014031E43F: lea         rcx,[rbp+0000000000000410h]
  000000014031E446: lea         rdx,[rbp+0000000000000280h]
  000000014031E44D: call        0000000140013C30
  000000014031E452: nop
  000000014031E453: cmp         dword ptr [rbp+0000000000000410h],1
  000000014031E45A: jne         000000014031E4FA
  000000014031E460: mov         rdx,qword ptr [rbp+0000000000000418h]
  000000014031E467: lea         rcx,[rbp+0000000000000280h]
  000000014031E46E: call        00000001403169A0
  000000014031E473: nop
  000000014031E474: mov         rax,qword ptr [rbp+0000000000000290h]
  000000014031E47B: movupd      xmm0,xmmword ptr [rbp+0000000000000280h]
  000000014031E483: movapd      xmmword ptr [rbp+00000000000003F0h],xmm0
  000000014031E48B: mov         qword ptr [rbp+0000000000000400h],rax
  000000014031E492: mov         qword ptr [rsi+18h],rax
  000000014031E496: movupd      xmmword ptr [rsi+8],xmm0
  000000014031E49B: mov         qword ptr [rsi],0FFFFFFFFFFFFFFFFh
  000000014031E4A2: mov         rdx,qword ptr [rbp+0000000000000518h]
  000000014031E4A9: test        rdx,rdx
  000000014031E4AC: je          000000014031E2A8
  000000014031E4B2: mov         r8d,1
  000000014031E4B8: mov         rcx,qword ptr [rbp+0000000000000508h]
  000000014031E4BF: call        0000000140001090
  000000014031E4C4: jmp         000000014031E2A8
  000000014031E4C9: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E4D0: lea         rcx,[rbp+0000000000000280h]
  000000014031E4D7: call        0000000140316910
  000000014031E4DC: nop
  000000014031E4DD: movupd      xmm0,xmmword ptr [rbp+0000000000000280h]
  000000014031E4E5: mov         rax,qword ptr [rbp+0000000000000290h]
  000000014031E4EC: movupd      xmmword ptr [rsi+8],xmm0
  000000014031E4F1: mov         qword ptr [rsi+18h],rax
  000000014031E4F5: jmp         000000014031E2A1
  000000014031E4FA: lea         r12,[rbp+0000000000000418h]
  000000014031E501: mov         rax,qword ptr [r12+10h]
  000000014031E506: movupd      xmm0,xmmword ptr [r12]
  000000014031E50C: movapd      xmmword ptr [rbp+00000000000003F0h],xmm0
  000000014031E514: mov         qword ptr [rbp+0000000000000400h],rax
  000000014031E51B: movapd      xmmword ptr [rbp+0000000000000260h],xmm0
  000000014031E523: mov         qword ptr [rbp+0000000000000270h],rax
  000000014031E52A: mov         rdx,qword ptr [rbp+0000000000000518h]
  000000014031E531: test        rdx,rdx
  000000014031E534: je          000000014031E549
  000000014031E536: mov         r8d,1
  000000014031E53C: mov         rcx,qword ptr [rbp+0000000000000508h]
  000000014031E543: call        0000000140001090
  000000014031E548: nop
  000000014031E549: lea         rcx,[rbp+0000000000000280h]
  000000014031E550: mov         rdx,r14
  000000014031E553: mov         r8,r15
  000000014031E556: call        000000014085C240
  000000014031E55B: nop
  000000014031E55C: mov         rax,qword ptr [rbp+0000000000000280h]
  000000014031E563: cmp         rax,2
  000000014031E567: jne         000000014031E5A0
  000000014031E569: mov         rdx,qword ptr [rbp+0000000000000288h]
  000000014031E570: lea         rcx,[rbp+00000000000004F0h]
  000000014031E577: call        0000000140316A10
  000000014031E57C: nop
  000000014031E57D: mov         rax,qword ptr [rbp+0000000000000500h]
  000000014031E584: movupd      xmm0,xmmword ptr [rbp+00000000000004F0h]
  000000014031E58C: movapd      xmmword ptr [rbp+0000000000000220h],xmm0
  000000014031E594: mov         qword ptr [rbp+0000000000000230h],rax
  000000014031E59B: jmp         000000014031E666
  000000014031E5A0: lea         rdx,[rbp+0000000000000288h]
  000000014031E5A7: mov         rcx,qword ptr [rdx+10h]
  000000014031E5AB: mov         qword ptr [rbp+0000000000000400h],rcx
  000000014031E5B2: movups      xmm0,xmmword ptr [rdx]
  000000014031E5B5: movups      xmm1,xmmword ptr [rbp+00000000000002A0h]
  000000014031E5BC: movups      xmm2,xmmword ptr [rbp+00000000000002B0h]
  000000014031E5C3: movups      xmm3,xmmword ptr [rbp+00000000000002C0h]
  000000014031E5CA: movups      xmm4,xmmword ptr [rbp+00000000000002D0h]
  000000014031E5D1: movups      xmmword ptr [rbp-18h],xmm1
  000000014031E5D5: movups      xmmword ptr [rbp-8],xmm2
  000000014031E5D9: movups      xmmword ptr [rbp+8],xmm3
  000000014031E5DD: movups      xmmword ptr [rbp+18h],xmm4
  000000014031E5E1: movups      xmm1,xmmword ptr [rbp+00000000000002E0h]
  000000014031E5E8: movups      xmmword ptr [rbp+28h],xmm1
  000000014031E5EC: movaps      xmmword ptr [rbp+0000000000000220h],xmm0
  000000014031E5F3: mov         qword ptr [rbp+0000000000000230h],rcx
  000000014031E5FA: mov         qword ptr [rbp-38h],rax
  000000014031E5FE: mov         rax,qword ptr [rbp+0000000000000230h]
  000000014031E605: mov         qword ptr [rbp-20h],rax
  000000014031E609: movapd      xmm0,xmmword ptr [rbp+0000000000000220h]
  000000014031E611: movupd      xmmword ptr [rbp-30h],xmm0
  000000014031E616: lea         rcx,[rbp+0000000000000410h]
  000000014031E61D: lea         rdx,[rbp-38h]
  000000014031E621: call        00000001400ED310
  000000014031E626: nop
  000000014031E627: mov         rax,qword ptr [rbp+0000000000000410h]
  000000014031E62E: cmp         rax,2
  000000014031E632: jne         000000014031E67B
  000000014031E634: mov         rdx,qword ptr [rbp+0000000000000418h]
  000000014031E63B: lea         rcx,[rbp+0000000000000280h]
  000000014031E642: call        0000000140316AA0
  000000014031E647: nop
  000000014031E648: mov         rax,qword ptr [rbp+0000000000000290h]
  000000014031E64F: movupd      xmm0,xmmword ptr [rbp+0000000000000280h]
  000000014031E657: movapd      xmmword ptr [rbp+0000000000000240h],xmm0
  000000014031E65F: mov         qword ptr [rbp+0000000000000250h],rax
  000000014031E666: mov         qword ptr [rsi+18h],rax
  000000014031E66A: movupd      xmmword ptr [rsi+8],xmm0
  000000014031E66F: mov         qword ptr [rsi],0FFFFFFFFFFFFFFFFh
  000000014031E676: jmp         000000014031E798
  000000014031E67B: mov         rcx,qword ptr [r12+10h]
  000000014031E680: movups      xmm0,xmmword ptr [r12]
  000000014031E685: movups      xmm1,xmmword ptr [rbp+0000000000000430h]
  000000014031E68C: movups      xmm2,xmmword ptr [rbp+0000000000000440h]
  000000014031E693: movups      xmm3,xmmword ptr [rbp+0000000000000450h]
  000000014031E69A: movups      xmm4,xmmword ptr [rbp+0000000000000460h]
  000000014031E6A1: movups      xmmword ptr [rbp+00000000000004A0h],xmm1
  000000014031E6A8: movups      xmmword ptr [rbp+00000000000004B0h],xmm2
  000000014031E6AF: movups      xmmword ptr [rbp+00000000000004C0h],xmm3
  000000014031E6B6: movups      xmmword ptr [rbp+00000000000004D0h],xmm4
  000000014031E6BD: movups      xmm1,xmmword ptr [rbp+0000000000000470h]
  000000014031E6C4: movups      xmmword ptr [rbp+00000000000004E0h],xmm1
  000000014031E6CB: movaps      xmmword ptr [rbp+0000000000000240h],xmm0
  000000014031E6D2: mov         qword ptr [rbp+0000000000000250h],rcx
  000000014031E6D9: mov         rcx,qword ptr [rbp+0000000000000250h]
  000000014031E6E0: mov         qword ptr [rbp+0000000000000498h],rcx
  000000014031E6E7: movapd      xmm0,xmmword ptr [rbp+0000000000000240h]
  000000014031E6EF: movupd      xmmword ptr [rbp+0000000000000488h],xmm0
  000000014031E6F7: mov         qword ptr [rbp+0000000000000480h],rax
  000000014031E6FE: mov         rax,qword ptr [rbp+00000000000004A0h]
  000000014031E705: cmp         rax,0FFFFFFFFFFFFFFFEh
  000000014031E709: je          000000014031E73D
  000000014031E70B: cmp         rax,0FFFFFFFFFFFFFFFFh
  000000014031E70F: jne         000000014031E71A
  000000014031E711: movzx       eax,byte ptr [rbp+00000000000004A8h]
  000000014031E718: jmp         000000014031E739
  000000014031E71A: mov         rcx,qword ptr [rbp+00000000000004A8h]
  000000014031E721: mov         rdx,qword ptr [rbp+00000000000004B0h]
  000000014031E728: mov         byte ptr [rbp+0000000000000526h],1
  000000014031E72F: call        000000014085AA40
  000000014031E734: nop
  000000014031E735: cmp         al,0FFh
  000000014031E737: je          000000014031E73D
  000000014031E739: test        al,al
  000000014031E73B: je          000000014031E7B1
  000000014031E73D: call        00000001400010C0
  000000014031E742: mov         ecx,1Ch
  000000014031E747: mov         edx,1
  000000014031E74C: call        0000000140001080
  000000014031E751: test        rax,rax
  000000014031E754: je          000000014031F154
  000000014031E75A: movups      xmm0,xmmword ptr [0000000141F0DE28h]
  000000014031E761: movups      xmmword ptr [rax+0Ch],xmm0
  000000014031E765: movupd      xmm0,xmmword ptr [0000000141F0DE1Ch]
  000000014031E76D: movupd      xmmword ptr [rax],xmm0
  000000014031E771: mov         qword ptr [rsi+8],1Ch
  000000014031E779: mov         qword ptr [rsi+10h],rax
  000000014031E77D: mov         qword ptr [rsi+18h],1Ch
  000000014031E785: mov         qword ptr [rsi],0FFFFFFFFFFFFFFFFh
  000000014031E78C: lea         rcx,[rbp+0000000000000480h]
  000000014031E793: call        00000001402E3300
  000000014031E798: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E79F: lea         rcx,[rbp+0000000000000260h]
  000000014031E7A6: call        00000001402DBB50
  000000014031E7AB: nop
  000000014031E7AC: jmp         000000014031E2A8
  000000014031E7B1: movups      xmm0,xmmword ptr [rbp+00000000000004E0h]
  000000014031E7B8: movaps      xmmword ptr [rbp+00000000000002E0h],xmm0
  000000014031E7BF: movups      xmm0,xmmword ptr [rbp+00000000000004D0h]
  000000014031E7C6: movaps      xmmword ptr [rbp+00000000000002D0h],xmm0
  000000014031E7CD: movups      xmm0,xmmword ptr [rbp+00000000000004C0h]
  000000014031E7D4: movaps      xmmword ptr [rbp+00000000000002C0h],xmm0
  000000014031E7DB: movupd      xmm0,xmmword ptr [rbp+0000000000000480h]
  000000014031E7E3: movups      xmm1,xmmword ptr [rbp+0000000000000490h]
  000000014031E7EA: movups      xmm2,xmmword ptr [rbp+00000000000004A0h]
  000000014031E7F1: movups      xmm3,xmmword ptr [rbp+00000000000004B0h]
  000000014031E7F8: movaps      xmmword ptr [rbp+00000000000002B0h],xmm3
  000000014031E7FF: movaps      xmmword ptr [rbp+00000000000002A0h],xmm2
  000000014031E806: movaps      xmmword ptr [rbp+0000000000000290h],xmm1
  000000014031E80D: movapd      xmmword ptr [rbp+0000000000000280h],xmm0
  000000014031E815: mov         byte ptr [rbp+0000000000000526h],0
  000000014031E81C: lea         r15,[rbp+0000000000000410h]
  000000014031E823: lea         rdx,[rbp+0000000000000280h]
  000000014031E82A: mov         rcx,r15
  000000014031E82D: call        00000001400ECE90
  000000014031E832: nop
  000000014031E833: cmp         qword ptr [rbp+0000000000000410h],0FFFFFFFFFFFFFFFFh
  000000014031E83B: je          000000014031E8FA
  000000014031E841: movupd      xmm0,xmmword ptr [rbp+0000000000000410h]
  000000014031E849: movups      xmm1,xmmword ptr [rbp+0000000000000420h]
  000000014031E850: movups      xmm2,xmmword ptr [rbp+0000000000000430h]
  000000014031E857: movups      xmm3,xmmword ptr [rbp+0000000000000440h]
  000000014031E85E: movaps      xmmword ptr [rbp+00000000000002B0h],xmm3
  000000014031E865: movaps      xmmword ptr [rbp+00000000000002A0h],xmm2
  000000014031E86C: movaps      xmmword ptr [rbp+0000000000000290h],xmm1
  000000014031E873: movapd      xmmword ptr [rbp+0000000000000280h],xmm0
  000000014031E87B: mov         byte ptr [rbp+0000000000000526h],0
  000000014031E882: lea         rcx,[rbp+00000000000004F0h]
  000000014031E889: lea         rdx,[rbp+0000000000000280h]
  000000014031E890: call        0000000140316B30
  000000014031E895: nop
  000000014031E896: movupd      xmm0,xmmword ptr [rbp+00000000000004F0h]
  000000014031E89E: mov         rax,qword ptr [rbp+0000000000000500h]
  000000014031E8A5: movupd      xmmword ptr [rsi+8],xmm0
  000000014031E8AA: mov         qword ptr [rsi+18h],rax
  000000014031E8AE: mov         qword ptr [rsi],0FFFFFFFFFFFFFFFFh
  000000014031E8B5: jmp         000000014031E798
  000000014031E8BA: lea         rax,[rbp+38h]
  000000014031E8BE: mov         qword ptr [rbp+0000000000000280h],rax
  000000014031E8C5: lea         rax,[0000000140053740h]
  000000014031E8CC: mov         qword ptr [rbp+0000000000000288h],rax
  000000014031E8D3: mov         byte ptr [rbp+0000000000000527h],1
  000000014031E8DA: lea         rdx,[0000000141F0DC2Bh]
  000000014031E8E1: lea         rcx,[rbp+0000000000000480h]
  000000014031E8E8: lea         r8,[rbp+0000000000000280h]
  000000014031E8EF: call        0000000140A59E40
  000000014031E8F4: nop
  000000014031E8F5: jmp         000000014031E272
  000000014031E8FA: mov         r9d,dword ptr [rbp+0000000000000418h]
  000000014031E901: mov         eax,dword ptr [rbp+000000000000041Ch]
  000000014031E907: mov         dword ptr [rbp+00000000000004F0h],r9d
  000000014031E90E: mov         dword ptr [rbp+0000000000000410h],eax
  000000014031E914: cmp         r9,2000h
  000000014031E91B: ja          000000014031EA43
  000000014031E921: cmp         eax,2000h
  000000014031E926: ja          000000014031EA43
  000000014031E92C: mov         rcx,rax
  000000014031E92F: imul        rcx,r9
  000000014031E933: cmp         rcx,4000001h
  000000014031E93A: jae         000000014031EA43
  000000014031E940: mov         byte ptr [rbp+0000000000000526h],0
  000000014031E947: mov         dword ptr [rsp+20h],eax
  000000014031E94B: lea         rcx,[rbp+0000000000000280h]
  000000014031E952: lea         rdx,[rbp+38h]
  000000014031E956: lea         r8,[rbp+0000000000000260h]
  000000014031E95D: call        000000014031BD10
  000000014031E962: nop
  000000014031E963: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031E96B: je          000000014031EAA7
  000000014031E971: mov         rax,qword ptr [rbp+0000000000000290h]
  000000014031E978: mov         qword ptr [rsi+18h],rax
  000000014031E97C: movupd      xmm0,xmmword ptr [rbp+0000000000000280h]
  000000014031E984: jmp         000000014031E66A
  000000014031E989: cmp         qword ptr [rbp+00000000000000A8h],9
  000000014031E991: jne         000000014031E9E5
  000000014031E993: mov         rax,qword ptr [rbp+00000000000000A0h]
  000000014031E99A: mov         rcx,6E702E73616C7461h
  000000014031E9A4: xor         rcx,qword ptr [rax]
  000000014031E9A7: movzx       eax,byte ptr [rax+8]
  000000014031E9AB: xor         rax,67h
  000000014031E9AF: or          rax,rcx
  000000014031E9B2: jne         000000014031E9E5
  000000014031E9B4: cmp         qword ptr [rbp+00000000000000C0h],0Ah
  000000014031E9BC: jne         000000014031E9E5
  000000014031E9BE: mov         rax,qword ptr [rbp+00000000000000B8h]
  000000014031E9C5: mov         rcx,736A2E73616C7461h
  000000014031E9CF: xor         rcx,qword ptr [rax]
  000000014031E9D2: movzx       eax,word ptr [rax+8]
  000000014031E9D6: xor         rax,6E6Fh
  000000014031E9DC: or          rax,rcx
  000000014031E9DF: je          000000014031EB05
  000000014031E9E5: call        00000001400010C0
  000000014031E9EA: mov         ebx,2Bh
  000000014031E9EF: mov         ecx,2Bh
  000000014031E9F4: mov         edx,1
  000000014031E9F9: call        0000000140001080
  000000014031E9FE: test        rax,rax
  000000014031EA01: je          000000014031F16D
  000000014031EA07: movups      xmm0,xmmword ptr [0000000141F0DC1Bh]
  000000014031EA0E: movups      xmmword ptr [rax+1Bh],xmm0
  000000014031EA12: movups      xmm0,xmmword ptr [0000000141F0DC10h]
  000000014031EA19: movups      xmmword ptr [rax+10h],xmm0
  000000014031EA1D: movupd      xmm0,xmmword ptr [0000000141F0DC00h]
  000000014031EA25: movupd      xmmword ptr [rax],xmm0
  000000014031EA29: mov         qword ptr [rbp+0000000000000480h],rbx
  000000014031EA30: mov         qword ptr [rbp+0000000000000488h],rax
  000000014031EA37: mov         qword ptr [rbp+0000000000000490h],rbx
  000000014031EA3E: jmp         000000014031E280
  000000014031EA43: lea         rax,[rbp+00000000000004F0h]
  000000014031EA4A: mov         qword ptr [rbp+0000000000000280h],rax
  000000014031EA51: lea         rax,[0000000140A66AD0h]
  000000014031EA58: mov         qword ptr [rbp+0000000000000288h],rax
  000000014031EA5F: mov         qword ptr [rbp+0000000000000290h],r15
  000000014031EA66: mov         qword ptr [rbp+0000000000000298h],rax
  000000014031EA6D: mov         byte ptr [rbp+0000000000000526h],0
  000000014031EA74: lea         rdx,[0000000141F0DDF2h]
  000000014031EA7B: lea         rcx,[rbp+00000000000001A8h]
  000000014031EA82: lea         r8,[rbp+0000000000000280h]
  000000014031EA89: call        0000000140A59E40
  000000014031EA8E: nop
  000000014031EA8F: mov         rax,qword ptr [rbp+00000000000001B8h]
  000000014031EA96: mov         qword ptr [rsi+18h],rax
  000000014031EA9A: movupd      xmm0,xmmword ptr [rbp+00000000000001A8h]
  000000014031EAA2: jmp         000000014031E66A
  000000014031EAA7: lea         rdx,[rbp+38h]
  000000014031EAAB: mov         r8d,170h
  000000014031EAB1: mov         rcx,rsi
  000000014031EAB4: call        0000000140A7B220
  000000014031EAB9: mov         byte ptr [rbp+0000000000000527h],0
  000000014031EAC0: lea         rcx,[rbp+0000000000000260h]
  000000014031EAC7: call        00000001402DBB50
  000000014031EACC: nop
  000000014031EACD: mov         rdx,qword ptr [rbp+00000000000001E0h]
  000000014031EAD4: test        rdx,rdx
  000000014031EAD7: je          000000014031EAE7
  000000014031EAD9: mov         r8d,1
  000000014031EADF: mov         rcx,r14
  000000014031EAE2: call        0000000140001090
  000000014031EAE7: mov         rdx,qword ptr [rbp+0000000000000200h]
  000000014031EAEE: test        rdx,rdx
  000000014031EAF1: je          000000014031DFA4
  000000014031EAF7: mov         r8d,1
  000000014031EAFD: mov         rcx,rbx
  000000014031EB00: jmp         000000014031DF9F
  000000014031EB05: mov         r8d,dword ptr [rbp+0000000000000180h]
  000000014031EB0C: lea         eax,[r8-1]
  000000014031EB10: cmp         eax,7FFh
  000000014031EB15: ja          000000014031EE5E
  000000014031EB1B: mov         r9d,dword ptr [rbp+0000000000000184h]
  000000014031EB22: lea         eax,[r9-1]
  000000014031EB26: cmp         eax,800h
  000000014031EB2B: jae         000000014031EE5E
  000000014031EB31: lea         rdx,[rbp+00000000000000C8h]
  000000014031EB38: mov         byte ptr [rbp+0000000000000527h],1
  000000014031EB3F: lea         rcx,[rbp+0000000000000280h]
  000000014031EB46: call        000000014031C550
  000000014031EB4B: nop
  000000014031EB4C: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031EB54: jne         000000014031E3B2
  000000014031EB5A: lea         rcx,[rbp+0000000000000188h]
  000000014031EB61: lea         rdx,[0000000141F0D8CBh]
  000000014031EB68: mov         r8d,4
  000000014031EB6E: call        00000001402B2540
  000000014031EB73: test        rax,rax
  000000014031EB76: je          000000014031EEF9
  000000014031EB7C: mov         rax,qword ptr [rbp+0000000000000188h]
  000000014031EB83: mov         rcx,qword ptr [rbp+0000000000000190h]
  000000014031EB8A: xor         edx,edx
  000000014031EB8C: mov         r8,rax
  000000014031EB8F: test        rax,rax
  000000014031EB92: setne       dl
  000000014031EB95: je          000000014031EB9E
  000000014031EB97: mov         r8,qword ptr [rbp+0000000000000198h]
  000000014031EB9E: mov         qword ptr [rbp+0000000000000280h],rdx
  000000014031EBA5: mov         qword ptr [rbp+0000000000000288h],0
  000000014031EBB0: mov         qword ptr [rbp+0000000000000290h],rax
  000000014031EBB7: mov         qword ptr [rbp+0000000000000298h],rcx
  000000014031EBBE: mov         qword ptr [rbp+00000000000002A0h],rdx
  000000014031EBC5: mov         qword ptr [rbp+00000000000002A8h],0
  000000014031EBD0: mov         qword ptr [rbp+00000000000002B0h],rax
  000000014031EBD7: mov         qword ptr [rbp+00000000000002B8h],rcx
  000000014031EBDE: mov         qword ptr [rbp+00000000000002C0h],r8
  000000014031EBE5: movsd       xmm6,mmword ptr [0000000141F0B760h]
  000000014031EBED: movsd       xmm7,mmword ptr [0000000141F0B768h]
  000000014031EBF5: movsd       xmm8,mmword ptr [0000000141F0B748h]
  000000014031EBFE: mov         byte ptr [rbp+0000000000000527h],1
  000000014031EC05: lea         rcx,[rbp+0000000000000280h]
  000000014031EC0C: call        00000001402DE910
  000000014031EC11: mov         qword ptr [rbp+0000000000000510h],rdx
  000000014031EC18: test        rax,rax
  000000014031EC1B: je          000000014031EF6D
  000000014031EC21: mov         qword ptr [rbp+00000000000004F0h],rax
  000000014031EC28: mov         rcx,qword ptr [rax+8]
  000000014031EC2C: mov         qword ptr [rbp+0000000000000508h],rcx
  000000014031EC33: mov         rax,qword ptr [rax+10h]
  000000014031EC37: mov         qword ptr [rbp+0000000000000518h],rax
  000000014031EC3E: xor         r13d,r13d
  000000014031EC41: jmp         000000014031EC54
  000000014031EC43: add         r13,10h
  000000014031EC47: cmp         r13,1C0h
  000000014031EC4E: je          000000014031EEB6
  000000014031EC54: lea         rax,[0000000141F0D9B8h]
  000000014031EC5B: mov         rcx,qword ptr [rbp+0000000000000518h]
  000000014031EC62: cmp         qword ptr [r13+rax+8],rcx
  000000014031EC67: jne         000000014031EC43
  000000014031EC69: lea         rax,[0000000141F0D9B8h]
  000000014031EC70: mov         rcx,qword ptr [r13+rax]
  000000014031EC75: mov         rdx,qword ptr [rbp+0000000000000508h]
  000000014031EC7C: mov         r8,qword ptr [rbp+0000000000000518h]
  000000014031EC83: call        0000000140A7B8B0
  000000014031EC88: test        eax,eax
  000000014031EC8A: jne         000000014031EC43
  000000014031EC8C: mov         rax,qword ptr [rbp+0000000000000510h]
  000000014031EC93: mov         rax,qword ptr [rax+50h]
  000000014031EC97: lea         rcx,[rax+FFFFFFFFFFFFFEFFh]
  000000014031EC9E: cmp         rcx,0FFFFFFFFFFFFFF00h
  000000014031ECA5: jb          000000014031F0B6
  000000014031ECAB: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ECB2: movq        xmm0,mmword ptr [rcx+58h]
  000000014031ECB7: movq        rcx,xmm0
  000000014031ECBC: shr         rcx,34h
  000000014031ECC0: and         ecx,7FFh
  000000014031ECC6: cmp         ecx,7FEh
  000000014031ECCC: ja          000000014031F010
  000000014031ECD2: ucomisd     xmm0,xmm6
  000000014031ECD6: jb          000000014031F010
  000000014031ECDC: ucomisd     xmm7,xmm0
  000000014031ECE0: jb          000000014031F010
  000000014031ECE6: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ECED: cmp         dword ptr [rcx],1
  000000014031ECF0: jne         000000014031ED07
  000000014031ECF2: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ECF9: cmp         qword ptr [rcx+8],36EE80h
  000000014031ED01: ja          000000014031F073
  000000014031ED07: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ED0E: cmp         dword ptr [rcx+20h],1
  000000014031ED12: jne         000000014031ED29
  000000014031ED14: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ED1B: cmp         qword ptr [rcx+28h],36EE80h
  000000014031ED23: ja          000000014031F073
  000000014031ED29: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ED30: cmp         dword ptr [rcx+10h],1
  000000014031ED34: jne         000000014031ED4B
  000000014031ED36: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ED3D: cmp         qword ptr [rcx+18h],3E8h
  000000014031ED45: ja          000000014031F073
  000000014031ED4B: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ED52: cmp         dword ptr [rcx+30h],1
  000000014031ED56: jne         000000014031EDE6
  000000014031ED5C: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031ED63: movq        xmm0,mmword ptr [rcx+38h]
  000000014031ED68: movq        rcx,xmm0
  000000014031ED6D: mov         rdx,rcx
  000000014031ED70: mov         r8,7FFFFFFFFFFFFFFFh
  000000014031ED7A: and         rdx,r8
  000000014031ED7D: lea         r8,[rdx-1]
  000000014031ED81: mov         r9,0FFFFFFFFFFFFFh
  000000014031ED8B: cmp         r8,r9
  000000014031ED8E: setb        r8b
  000000014031ED92: test        rcx,rcx
  000000014031ED95: sets        cl
  000000014031ED98: and         r8b,cl
  000000014031ED9B: mov         r9,7FF0000000000000h
  000000014031EDA5: cmp         rdx,r9
  000000014031EDA8: setg        r9b
  000000014031EDAC: sete        r10b
  000000014031EDB0: or          r10b,r9b
  000000014031EDB3: or          r10b,r8b
  000000014031EDB6: mov         r8,0FFF0000000000000h
  000000014031EDC0: add         rdx,r8
  000000014031EDC3: shr         rdx,35h
  000000014031EDC7: cmp         edx,3FFh
  000000014031EDCD: setb        dl
  000000014031EDD0: and         dl,cl
  000000014031EDD2: or          dl,r10b
  000000014031EDD5: jne         000000014031F073
  000000014031EDDB: ucomisd     xmm8,xmm0
  000000014031EDE0: jb          000000014031F073
  000000014031EDE6: mov         rcx,qword ptr [rbp+0000000000000510h]
  000000014031EDED: mov         r13,qword ptr [rcx+48h]
  000000014031EDF1: lea         rax,[rax+rax*2]
  000000014031EDF5: lea         rax,[rax*8+0000000000000000h]
  000000014031EDFD: add         rax,r13
  000000014031EE00: mov         qword ptr [rbp+0000000000000518h],rax
  000000014031EE07: mov         rdx,qword ptr [r13+8]
  000000014031EE0B: mov         r8,qword ptr [r13+10h]
  000000014031EE0F: mov         byte ptr [rbp+0000000000000527h],1
  000000014031EE16: lea         rax,[0000000141F0DBAFh]
  000000014031EE1D: mov         qword ptr [rsp+20h],rax
  000000014031EE22: mov         qword ptr [rsp+28h],0Ah
  000000014031EE2B: mov         r9d,80h
  000000014031EE31: lea         rcx,[rbp+0000000000000410h]
  000000014031EE38: call        000000014031BBC0
  000000014031EE3D: nop
  000000014031EE3E: cmp         qword ptr [rbp+0000000000000410h],0FFFFFFFFFFFFFFFFh
  000000014031EE46: jne         000000014031EF3E
  000000014031EE4C: add         r13,18h
  000000014031EE50: cmp         r13,qword ptr [rbp+0000000000000518h]
  000000014031EE57: jne         000000014031EE07
  000000014031EE59: jmp         000000014031EBFE
  000000014031EE5E: lea         rax,[rbp+0000000000000180h]
  000000014031EE65: lea         rcx,[rbp+0000000000000184h]
  000000014031EE6C: mov         qword ptr [rbp+0000000000000280h],rax
  000000014031EE73: lea         rax,[0000000140A66AD0h]
  000000014031EE7A: mov         qword ptr [rbp+0000000000000288h],rax
  000000014031EE81: mov         qword ptr [rbp+0000000000000290h],rcx
  000000014031EE88: mov         qword ptr [rbp+0000000000000298h],rax
  000000014031EE8F: mov         byte ptr [rbp+0000000000000527h],1
  000000014031EE96: lea         rdx,[0000000141F0D8B1h]
  000000014031EE9D: lea         rcx,[rbp+0000000000000480h]
  000000014031EEA4: lea         r8,[rbp+0000000000000280h]
  000000014031EEAB: call        0000000140A59E40
  000000014031EEB0: nop
  000000014031EEB1: jmp         000000014031E272
  000000014031EEB6: lea         rax,[rbp+00000000000004F0h]
  000000014031EEBD: mov         qword ptr [rbp+0000000000000410h],rax
  000000014031EEC4: lea         rax,[00000001402DD2E0h]
  000000014031EECB: mov         qword ptr [rbp+0000000000000418h],rax
  000000014031EED2: mov         byte ptr [rbp+0000000000000527h],1
  000000014031EED9: lea         rdx,[0000000141F0DB78h]
  000000014031EEE0: lea         rcx,[rbp+0000000000000480h]
  000000014031EEE7: lea         r8,[rbp+0000000000000410h]
  000000014031EEEE: call        0000000140A59E40
  000000014031EEF3: nop
  000000014031EEF4: jmp         000000014031E272
  000000014031EEF9: call        00000001400010C0
  000000014031EEFE: mov         ebx,24h
  000000014031EF03: mov         ecx,24h
  000000014031EF08: mov         edx,1
  000000014031EF0D: call        0000000140001080
  000000014031EF12: test        rax,rax
  000000014031EF15: je          000000014031F186
  000000014031EF1B: movups      xmm0,xmmword ptr [0000000141F0D8DFh]
  000000014031EF22: movups      xmmword ptr [rax+10h],xmm0
  000000014031EF26: movupd      xmm0,xmmword ptr [0000000141F0D8CFh]
  000000014031EF2E: movupd      xmmword ptr [rax],xmm0
  000000014031EF32: mov         dword ptr [rax+20h],65746174h
  000000014031EF39: jmp         000000014031EA29
  000000014031EF3E: mov         rax,qword ptr [rbp+0000000000000420h]
  000000014031EF45: mov         qword ptr [rbp+0000000000000490h],rax
  000000014031EF4C: movups      xmm0,xmmword ptr [rbp+0000000000000410h]
  000000014031EF53: movaps      xmmword ptr [rbp+0000000000000480h],xmm0
  000000014031EF5A: cmp         qword ptr [rbp+0000000000000480h],0FFFFFFFFFFFFFFFFh
  000000014031EF62: jne         000000014031E280
  000000014031EF68: jmp         000000014031E3DE
  000000014031EF6D: cmp         qword ptr [rbp+0000000000000150h],0FFFFFFFFFFFFFFFFh
  000000014031EF75: je          000000014031EFBA
  000000014031EF77: lea         rax,[rbp+0000000000000150h]
  000000014031EF7E: mov         qword ptr [rbp+0000000000000410h],rax
  000000014031EF85: mov         rax,qword ptr [rbp+0000000000000158h]
  000000014031EF8C: mov         rcx,qword ptr [rbp+0000000000000160h]
  000000014031EF93: cmp         rcx,6
  000000014031EF97: je          000000014031F0F9
  000000014031EF9D: cmp         rcx,8
  000000014031EFA1: jne         000000014031F111
  000000014031EFA7: mov         rcx,647261646E617473h
  000000014031EFB1: cmp         qword ptr [rax],rcx
  000000014031EFB4: jne         000000014031F111
  000000014031EFBA: cmp         qword ptr [rbp+0000000000000168h],0FFFFFFFFFFFFFFFFh
  000000014031EFC2: je          000000014031E3DE
  000000014031EFC8: mov         rdx,qword ptr [rbp+0000000000000170h]
  000000014031EFCF: mov         r8,qword ptr [rbp+0000000000000178h]
  000000014031EFD6: mov         r9,qword ptr [rbp+0000000000000188h]
  000000014031EFDD: mov         rax,qword ptr [rbp+0000000000000190h]
  000000014031EFE4: mov         byte ptr [rbp+0000000000000527h],1
  000000014031EFEB: mov         qword ptr [rsp+20h],rax
  000000014031EFF0: lea         rcx,[rbp+0000000000000280h]
  000000014031EFF7: call        000000014031CED0
  000000014031EFFC: nop
  000000014031EFFD: cmp         qword ptr [rbp+0000000000000280h],0FFFFFFFFFFFFFFFFh
  000000014031F005: jne         000000014031E3B2
  000000014031F00B: jmp         000000014031E3DE
  000000014031F010: mov         rax,qword ptr [rbp+0000000000000510h]
  000000014031F017: add         rax,58h
  000000014031F01B: lea         rcx,[rbp+00000000000004F0h]
  000000014031F022: mov         qword ptr [rbp+0000000000000410h],rcx
  000000014031F029: lea         rcx,[00000001402DD2E0h]
  000000014031F030: mov         qword ptr [rbp+0000000000000418h],rcx
  000000014031F037: mov         qword ptr [rbp+0000000000000420h],rax
  000000014031F03E: lea         rax,[0000000140A666D0h]
  000000014031F045: mov         qword ptr [rbp+0000000000000428h],rax
  000000014031F04C: mov         byte ptr [rbp+0000000000000527h],1
  000000014031F053: lea         rdx,[0000000141F0DB92h]
  000000014031F05A: lea         rcx,[rbp+0000000000000480h]
  000000014031F061: lea         r8,[rbp+0000000000000410h]
  000000014031F068: call        0000000140A59E40
  000000014031F06D: nop
  000000014031F06E: jmp         000000014031E272
  000000014031F073: lea         rax,[rbp+00000000000004F0h]
  000000014031F07A: mov         qword ptr [rbp+0000000000000410h],rax
  000000014031F081: lea         rax,[00000001402DD2E0h]
  000000014031F088: mov         qword ptr [rbp+0000000000000418h],rax
  000000014031F08F: mov         byte ptr [rbp+0000000000000527h],1
  000000014031F096: lea         rdx,[0000000141F0DBB9h]
  000000014031F09D: lea         rcx,[rbp+0000000000000480h]
  000000014031F0A4: lea         r8,[rbp+0000000000000410h]
  000000014031F0AB: call        0000000140A59E40
  000000014031F0B0: nop
  000000014031F0B1: jmp         000000014031E272
  000000014031F0B6: lea         rax,[rbp+00000000000004F0h]
  000000014031F0BD: mov         qword ptr [rbp+0000000000000410h],rax
  000000014031F0C4: lea         rax,[00000001402DD2E0h]
  000000014031F0CB: mov         qword ptr [rbp+0000000000000418h],rax
  000000014031F0D2: mov         byte ptr [rbp+0000000000000527h],1
  000000014031F0D9: lea         rdx,[0000000141F0DBDFh]
  000000014031F0E0: lea         rcx,[rbp+0000000000000480h]
  000000014031F0E7: lea         r8,[rbp+0000000000000410h]
  000000014031F0EE: call        0000000140A59E40
  000000014031F0F3: nop
  000000014031F0F4: jmp         000000014031E272
  000000014031F0F9: mov         ecx,6576696Ch
  000000014031F0FE: xor         ecx,dword ptr [rax]
  000000014031F100: movzx       eax,word ptr [rax+4]
  000000014031F104: xor         eax,796Ch
  000000014031F109: or          eax,ecx
  000000014031F10B: je          000000014031EFBA
  000000014031F111: lea         rax,[rbp+0000000000000410h]
  000000014031F118: mov         qword ptr [rbp+0000000000000280h],rax
  000000014031F11F: lea         rax,[00000001402DD2E0h]
  000000014031F126: mov         qword ptr [rbp+0000000000000288h],rax
  000000014031F12D: mov         byte ptr [rbp+0000000000000527h],1
  000000014031F134: lea         rdx,[0000000141F0D8F3h]
  000000014031F13B: lea         rcx,[rbp+0000000000000480h]
  000000014031F142: lea         r8,[rbp+0000000000000280h]
  000000014031F149: call        0000000140A59E40
  000000014031F14E: nop
  000000014031F14F: jmp         000000014031E272
  000000014031F154: mov         byte ptr [rbp+0000000000000526h],1
  000000014031F15B: mov         ecx,1
  000000014031F160: mov         edx,1Ch
  000000014031F165: call        0000000140AA18DA
  000000014031F16A: nop
  000000014031F16B: jmp         000000014031F19D
  000000014031F16D: mov         byte ptr [rbp+0000000000000527h],1
  000000014031F174: mov         ecx,1
  000000014031F179: mov         edx,2Bh
  000000014031F17E: call        0000000140AA18DA
  000000014031F183: nop
  000000014031F184: jmp         000000014031F19D
  000000014031F186: mov         byte ptr [rbp+0000000000000527h],1
  000000014031F18D: mov         ecx,1
  000000014031F192: mov         edx,24h
  000000014031F197: call        0000000140AA18DA
  000000014031F19C: nop
  000000014031F19D: ud2

  Summary

      AA2000 .text
