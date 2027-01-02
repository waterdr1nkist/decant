<!-- The water the tools float on: three rows of waves, each slower and paler than the one before it. -->
<i class="a"></i><i class="b"></i><i class="c"></i>

<style>
  i { position: absolute; inset: 0 -340px 0; transform: translateX(-20px); }
  .a { top: -25px; background: var(--w-1); mask: var(--swell) 0 0 / 330px 24px repeat-x, linear-gradient(#000, #000) 0 23px / 100% 40px no-repeat; animation: roll-a 17s linear infinite; }
  .b { top: -17px; background: var(--w-2); mask: var(--wave) 90px 0 / 240px 18px repeat-x, linear-gradient(#000, #000) 0 17px / 100% 40px no-repeat; animation: roll-b 12s linear infinite; }
  .c { top: -6px; background: linear-gradient(var(--w-3), var(--w-4)); mask: var(--wave) 0 0 / 240px 16px repeat-x, linear-gradient(#000, #000) 0 15px / 100% 100% no-repeat; animation: roll-c 9s linear infinite; }
  @keyframes roll-a { to { transform: translateX(310px); } } @keyframes roll-b { from { transform: translateX(220px); } to { transform: translateX(-20px); } } @keyframes roll-c { to { transform: translateX(220px); } }
  :global([data-lite]) i { animation: none; }
</style>
