
Dump of file evidence\package\desk_pet.exe

File Type: EXECUTABLE IMAGE

  00000001400E9E90: push        rbp
  00000001400E9E91: push        r15
  00000001400E9E93: push        r14
  00000001400E9E95: push        r12
  00000001400E9E97: push        rsi
  00000001400E9E98: push        rdi
  00000001400E9E99: push        rbx
  00000001400E9E9A: sub         rsp,0D0h
  00000001400E9EA1: lea         rbp,[rsp+0000000000000080h]
  00000001400E9EA9: movaps      xmmword ptr [rbp+40h],xmm6
  00000001400E9EAD: mov         qword ptr [rbp+38h],0FFFFFFFFFFFFFFFEh
  00000001400E9EB5: mov         rsi,rcx
  00000001400E9EB8: mov         qword ptr [rbp+20h],rdx
  00000001400E9EBC: movzx       eax,byte ptr [rdx+38h]
  00000001400E9EC0: lea         rcx,[0000000141EF7908h]
  00000001400E9EC7: movsxd      rax,dword ptr [rcx+rax*4]
  00000001400E9ECB: add         rax,rcx
  00000001400E9ECE: jmp         rax
  00000001400E9ED0: mov         rax,qword ptr [rbp+20h]
  00000001400E9ED4: mov         r14d,dword ptr [rax+3Ch]
  00000001400E9ED8: lock inc    qword ptr [000000014227C3A8h]
  00000001400E9EE0: mov         byte ptr [000000014227C381h],4
  00000001400E9EE7: xor         eax,eax
  00000001400E9EE9: cmp         r14d,0Eh
  00000001400E9EED: sete        al
  00000001400E9EF0: lea         rdi,[rax+rax*2]
  00000001400E9EF4: add         rdi,3
  00000001400E9EF8: call        00000001400010C0
  00000001400E9EFD: mov         edx,1
  00000001400E9F02: mov         rcx,rdi
  00000001400E9F05: call        0000000140001080
  00000001400E9F0A: test        rax,rax
  00000001400E9F0D: je          00000001400EA357
  00000001400E9F13: mov         rbx,rax
  00000001400E9F16: cmp         r14d,0Eh
  00000001400E9F1A: lea         rax,[0000000141EF47DCh]
  00000001400E9F21: lea         rdx,[0000000141EF47E2h]
  00000001400E9F28: cmove       rdx,rax
  00000001400E9F2C: mov         rcx,rbx
  00000001400E9F2F: mov         r8,rdi
  00000001400E9F32: call        0000000140A7B220
  00000001400E9F37: mov         byte ptr [rbp-8],3
  00000001400E9F3B: mov         qword ptr [rbp],rdi
  00000001400E9F3F: mov         qword ptr [rbp+8],rbx
  00000001400E9F43: mov         qword ptr [rbp+10h],rdi
  00000001400E9F47: mov         byte ptr [rbp+18h],3
  00000001400E9F4B: jmp         00000001400EA1AF
  00000001400E9F50: mov         rax,qword ptr [rbp+20h]
  00000001400E9F54: movzx       eax,word ptr [rax+39h]
  00000001400E9F58: mov         word ptr [rbp+36h],ax
  00000001400E9F5C: lock inc    qword ptr [000000014227C3A0h]
  00000001400E9F64: mov         byte ptr [000000014227C381h],2
  00000001400E9F6B: lea         rax,[rbp+36h]
  00000001400E9F6F: mov         qword ptr [rbp-8],rax
  00000001400E9F73: lea         rax,[00000001401117D0h]
  00000001400E9F7A: mov         qword ptr [rbp],rax
  00000001400E9F7E: lea         rdx,[0000000141EF47E5h]
  00000001400E9F85: lea         rcx,[rbp-40h]
  00000001400E9F89: lea         r8,[rbp-8]
  00000001400E9F8D: call        0000000140A59E40
  00000001400E9F92: nop
  00000001400E9F93: mov         r15,qword ptr [rbp-40h]
  00000001400E9F97: mov         r12,qword ptr [rbp-38h]
  00000001400E9F9B: mov         rdi,qword ptr [rbp-30h]
  00000001400E9F9F: test        rdi,rdi
  00000001400E9FA2: jns         00000001400EA10D
  00000001400E9FA8: xor         r14d,r14d
  00000001400E9FAB: mov         qword ptr [rbp-10h],r12
  00000001400E9FAF: mov         qword ptr [rbp+28h],r15
  00000001400E9FB3: mov         rcx,r14
  00000001400E9FB6: mov         rdx,rdi
  00000001400E9FB9: call        0000000140AA18DA
  00000001400E9FBE: nop
  00000001400E9FBF: jmp         00000001400EA365
  00000001400E9FC4: lock inc    qword ptr [000000014227C3B0h]
  00000001400E9FCC: jmp         00000001400EA261
  00000001400E9FD1: mov         rax,qword ptr [rbp+20h]
  00000001400E9FD5: movzx       eax,word ptr [rax+39h]
  00000001400E9FD9: mov         word ptr [rbp+36h],ax
  00000001400E9FDD: lock inc    qword ptr [000000014227C390h]
  00000001400E9FE5: mov         byte ptr [000000014227C381h],1
  00000001400E9FEC: lea         rax,[rbp+36h]
  00000001400E9FF0: mov         qword ptr [rbp-8],rax
  00000001400E9FF4: lea         rax,[00000001401117D0h]
  00000001400E9FFB: mov         qword ptr [rbp],rax
  00000001400E9FFF: lea         rdx,[0000000141EF47E5h]
  00000001400EA006: lea         rcx,[rbp-40h]
  00000001400EA00A: lea         r8,[rbp-8]
  00000001400EA00E: call        0000000140A59E40
  00000001400EA013: nop
  00000001400EA014: mov         r15,qword ptr [rbp-40h]
  00000001400EA018: mov         r12,qword ptr [rbp-38h]
  00000001400EA01C: mov         rdi,qword ptr [rbp-30h]
  00000001400EA020: test        rdi,rdi
  00000001400EA023: jns         00000001400EA143
  00000001400EA029: xor         r14d,r14d
  00000001400EA02C: mov         qword ptr [rbp-10h],r12
  00000001400EA030: mov         qword ptr [rbp+28h],r15
  00000001400EA034: mov         rcx,r14
  00000001400EA037: mov         rdx,rdi
  00000001400EA03A: call        0000000140AA18DA
  00000001400EA03F: nop
  00000001400EA040: jmp         00000001400EA365
  00000001400EA045: mov         rax,qword ptr [rbp+20h]
  00000001400EA049: movups      xmm6,xmmword ptr [rax+40h]
  00000001400EA04D: lock inc    qword ptr [000000014227C388h]
  00000001400EA055: mov         byte ptr [000000014227C381h],3
  00000001400EA05C: mov         eax,dword ptr [000000014227B068h]
  00000001400EA062: test        eax,eax
  00000001400EA064: jne         00000001400EA2DD
  00000001400EA06A: movzx       ebx,byte ptr [000000014227C382h]
  00000001400EA071: mov         cl,1
  00000001400EA073: xor         eax,eax
  00000001400EA075: lock cmpxchg byte ptr [000000014227B040h],cl
  00000001400EA07D: jne         00000001400EA31B
  00000001400EA083: mov         rsi,qword ptr [000000014227C1A8h]
  00000001400EA08A: mov         rax,qword ptr [rsi]
  00000001400EA08D: shl         rax,1
  00000001400EA090: test        rax,rax
  00000001400EA093: jne         00000001400EA32D
  00000001400EA099: mov         dword ptr [rbp+28h],0
  00000001400EA0A0: movzx       eax,byte ptr [000000014227B041h]
  00000001400EA0A7: mov         rax,qword ptr [000000014227B048h]
  00000001400EA0AE: mov         qword ptr [000000014227B048h],1
  00000001400EA0B9: movups      xmmword ptr [000000014227B050h],xmm6
  00000001400EA0C0: test        bl,bl
  00000001400EA0C2: jne         00000001400EA0C9
  00000001400EA0C4: test        rax,rax
  00000001400EA0C7: jne         00000001400EA0D6
  00000001400EA0C9: lea         rcx,[000000014227B060h]
  00000001400EA0D0: call        0000000140A323B0
  00000001400EA0D5: nop
  00000001400EA0D6: cmp         byte ptr [rbp+28h],0
  00000001400EA0DA: jne         00000001400EA0EB
  00000001400EA0DC: mov         rax,qword ptr [rsi]
  00000001400EA0DF: shl         rax,1
  00000001400EA0E2: test        rax,rax
  00000001400EA0E5: jne         00000001400EA33D
  00000001400EA0EB: xor         eax,eax
  00000001400EA0ED: xchg        al,byte ptr [000000014227B040h]
  00000001400EA0F3: cmp         al,2
  00000001400EA0F5: jne         00000001400EA261
  00000001400EA0FB: lea         rcx,[000000014227B040h]
  00000001400EA102: call        0000000140AA00A0
  00000001400EA107: nop
  00000001400EA108: jmp         00000001400EA261
  00000001400EA10D: je          00000001400EA180
  00000001400EA10F: call        00000001400010C0
  00000001400EA114: mov         r14d,1
  00000001400EA11A: mov         edx,1
  00000001400EA11F: mov         rcx,rdi
  00000001400EA122: call        0000000140001080
  00000001400EA127: test        rax,rax
  00000001400EA12A: je          00000001400E9FAB
  00000001400EA130: mov         rbx,rax
  00000001400EA133: mov         rcx,rax
  00000001400EA136: mov         rdx,r12
  00000001400EA139: mov         r8,rdi
  00000001400EA13C: call        0000000140A7B220
  00000001400EA141: jmp         00000001400EA185
  00000001400EA143: je          00000001400EA2B6
  00000001400EA149: call        00000001400010C0
  00000001400EA14E: mov         r14d,1
  00000001400EA154: mov         edx,1
  00000001400EA159: mov         rcx,rdi
  00000001400EA15C: call        0000000140001080
  00000001400EA161: test        rax,rax
  00000001400EA164: je          00000001400EA02C
  00000001400EA16A: mov         rbx,rax
  00000001400EA16D: mov         rcx,rax
  00000001400EA170: mov         rdx,r12
  00000001400EA173: mov         r8,rdi
  00000001400EA176: call        0000000140A7B220
  00000001400EA17B: jmp         00000001400EA2BB
  00000001400EA180: mov         ebx,1
  00000001400EA185: mov         byte ptr [rbp-8],3
  00000001400EA189: mov         qword ptr [rbp],rdi
  00000001400EA18D: mov         qword ptr [rbp+8],rbx
  00000001400EA191: mov         qword ptr [rbp+10h],rdi
  00000001400EA195: mov         byte ptr [rbp+18h],1
  00000001400EA199: test        r15,r15
  00000001400EA19C: je          00000001400EA1AF
  00000001400EA19E: mov         r8d,1
  00000001400EA1A4: mov         rcx,r12
  00000001400EA1A7: mov         rdx,r15
  00000001400EA1AA: call        0000000140001090
  00000001400EA1AF: movzx       eax,byte ptr [000000014227C398h]
  00000001400EA1B6: test        al,al
  00000001400EA1B8: jne         00000001400EA203
  00000001400EA1BA: lea         rax,[rbp-8]
  00000001400EA1BE: mov         qword ptr [rsp+30h],rax
  00000001400EA1C3: lea         rax,[0000000141EF2F06h]
  00000001400EA1CA: mov         qword ptr [rsp+20h],rax
  00000001400EA1CF: mov         qword ptr [rsp+28h],0Eh
  00000001400EA1D8: lea         r8,[0000000141EF2F02h]
  00000001400EA1DF: lea         rcx,[rbp-40h]
  00000001400EA1E3: mov         r9d,4
  00000001400EA1E9: mov         rdx,rsi
  00000001400EA1EC: call        00000001401B5A20
  00000001400EA1F1: nop
  00000001400EA1F2: cmp         qword ptr [rbp-40h],0FFFFFFFFFFFFFFFFh
  00000001400EA1F7: je          00000001400EA203
  00000001400EA1F9: lea         rcx,[rbp-40h]
  00000001400EA1FD: call        00000001400E3BE0
  00000001400EA202: nop
  00000001400EA203: movzx       eax,byte ptr [000000014227C3B8h]
  00000001400EA20A: test        al,al
  00000001400EA20C: je          00000001400EA257
  00000001400EA20E: lea         rax,[rbp-8]
  00000001400EA212: mov         qword ptr [rsp+30h],rax
  00000001400EA217: lea         rax,[0000000141EF2F06h]
  00000001400EA21E: mov         qword ptr [rsp+20h],rax
  00000001400EA223: mov         qword ptr [rsp+28h],0Eh
  00000001400EA22C: lea         r8,[0000000141EF2F14h]
  00000001400EA233: lea         rcx,[rbp-40h]
  00000001400EA237: mov         r9d,8
  00000001400EA23D: mov         rdx,rsi
  00000001400EA240: call        00000001401B5A20
  00000001400EA245: nop
  00000001400EA246: cmp         qword ptr [rbp-40h],0FFFFFFFFFFFFFFFFh
  00000001400EA24B: je          00000001400EA257
  00000001400EA24D: lea         rcx,[rbp-40h]
  00000001400EA251: call        00000001400E3BE0
  00000001400EA256: nop
  00000001400EA257: lea         rcx,[rbp-8]
  00000001400EA25B: call        000000014000D5B0
  00000001400EA260: nop
  00000001400EA261: mov         rdi,qword ptr [rbp+20h]
  00000001400EA265: mov         rsi,qword ptr [rdi]
  00000001400EA268: cmp         rsi,0FFFFFFFFFFFFFFFFh
  00000001400EA26C: je          00000001400EA2A0
  00000001400EA26E: mov         rdx,qword ptr [rdi+18h]
  00000001400EA272: test        rdx,rdx
  00000001400EA275: jle         00000001400EA286
  00000001400EA277: mov         rcx,qword ptr [rdi+20h]
  00000001400EA27B: mov         r8d,1
  00000001400EA281: call        0000000140001090
  00000001400EA286: test        rsi,rsi
  00000001400EA289: je          00000001400EA2A0
  00000001400EA28B: mov         rcx,qword ptr [rdi+8]
  00000001400EA28F: add         rsi,rsi
  00000001400EA292: mov         r8d,2
  00000001400EA298: mov         rdx,rsi
  00000001400EA29B: call        0000000140001090
  00000001400EA2A0: movaps      xmm6,xmmword ptr [rbp+40h]
  00000001400EA2A4: add         rsp,0D0h
  00000001400EA2AB: pop         rbx
  00000001400EA2AC: pop         rdi
  00000001400EA2AD: pop         rsi
  00000001400EA2AE: pop         r12
  00000001400EA2B0: pop         r14
  00000001400EA2B2: pop         r15
  00000001400EA2B4: pop         rbp
  00000001400EA2B5: ret
  00000001400EA2B6: mov         ebx,1
  00000001400EA2BB: mov         byte ptr [rbp-8],3
  00000001400EA2BF: mov         qword ptr [rbp],rdi
  00000001400EA2C3: mov         qword ptr [rbp+8],rbx
  00000001400EA2C7: mov         qword ptr [rbp+10h],rdi
  00000001400EA2CB: mov         byte ptr [rbp+18h],0
  00000001400EA2CF: test        r15,r15
  00000001400EA2D2: jne         00000001400EA19E
  00000001400EA2D8: jmp         00000001400EA1AF
  00000001400EA2DD: lea         rax,[000000014227B040h]
  00000001400EA2E4: mov         qword ptr [rbp-8],rax
  00000001400EA2E8: lea         rax,[rbp-8]
  00000001400EA2EC: mov         qword ptr [rbp-40h],rax
  00000001400EA2F0: lea         rax,[0000000141EF2B38h]
  00000001400EA2F7: mov         qword ptr [rsp+20h],rax
  00000001400EA2FC: lea         rcx,[000000014227B068h]
  00000001400EA303: lea         r9,[0000000141EF2B50h]
  00000001400EA30A: lea         r8,[rbp-40h]
  00000001400EA30E: mov         dl,1
  00000001400EA310: call        0000000140AA0450
  00000001400EA315: nop
  00000001400EA316: jmp         00000001400EA06A
  00000001400EA31B: lea         rcx,[000000014227B040h]
  00000001400EA322: call        0000000140A9FFE0
  00000001400EA327: nop
  00000001400EA328: jmp         00000001400EA083
  00000001400EA32D: call        0000000140AA0C90
  00000001400EA332: nop
  00000001400EA333: xor         al,1
  00000001400EA335: mov         dword ptr [rbp+28h],eax
  00000001400EA338: jmp         00000001400EA0A0
  00000001400EA33D: call        0000000140AA0C90
  00000001400EA342: nop
  00000001400EA343: test        al,al
  00000001400EA345: jne         00000001400EA0EB
  00000001400EA34B: mov         byte ptr [000000014227B041h],1
  00000001400EA352: jmp         00000001400EA0EB
  00000001400EA357: mov         ecx,1
  00000001400EA35C: mov         rdx,rdi
  00000001400EA35F: call        0000000140AA18DA
  00000001400EA364: nop
  00000001400EA365: ud2

  Summary

      AA2000 .text
