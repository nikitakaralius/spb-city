export const STYLE = `#bench{position:fixed;inset:0;z-index:2;color:#fff;font:600 14px/1.2 system-ui,sans-serif;pointer-events:none;opacity:0;transition:opacity .14s}
#bench.on{opacity:1}#bench[hidden]{display:none}
#bench::before{content:'';position:absolute;inset:0;background:radial-gradient(closest-side,rgba(8,10,13,0) 35%,rgba(8,10,13,.42))}
#bench svg.lines{position:absolute;inset:0;width:100%;height:100%;fill:none;stroke:rgba(255,255,255,.4);stroke-width:1.5}#bench svg circle{fill:#ffce54;stroke:none}
#bench .tile,#bench h4,#bench .cursor{position:absolute;left:50%;top:50%}
#bench .tile{display:flex;flex-direction:column;align-items:center;justify-content:flex-end;gap:3px;box-sizing:border-box;padding:4px 4px 7px;border:1.5px solid transparent;border-radius:10px;background:rgba(14,16,19,.66);transition:background .1s,border-color .1s}
#bench .tile canvas{width:100%;min-height:0;flex:1;object-fit:contain;opacity:.8}#bench .tile i{flex:1;font:300 34px/44px system-ui,sans-serif;opacity:.45}#bench .tile span{font-size:12.5px;white-space:nowrap}
#bench .tile.fitted{border-color:#ffce54}#bench .tile.fitted span{color:#ffce54}#bench .tile.near{background:#fff;color:#14171a}#bench .tile.near span{color:#14171a}#bench .tile.near canvas{filter:invert(1);opacity:1}
#bench .tile.idle{opacity:.35}#bench svg [hidden]{display:none}
#bench .tile.missing{background:rgba(14,16,19,.4);border:1.5px dashed rgba(255,255,255,.25)}#bench .tile.missing :is(canvas,span){opacity:.35}#bench .tile.missing.near{background:rgba(14,16,19,.75);color:#fff;border-color:#fff}#bench .tile.missing.near span{color:#fff;opacity:.7}#bench .tile.missing.near canvas{filter:none;opacity:.6}
#bench h4{margin:0;font:600 13px/1 system-ui,sans-serif;white-space:nowrap;opacity:.75;text-shadow:0 1px 3px rgba(0,0,0,.8)}
#bench h3{position:absolute;left:0;right:0;bottom:50px;margin:0;text-align:center;font:700 22px/1 system-ui,sans-serif;text-shadow:0 1px 4px rgba(0,0,0,.8)}
#bench .cursor{width:10px;height:10px;margin:-5px;border-radius:50%;background:#fff;box-shadow:0 0 0 2px rgba(0,0,0,.45)}
#bench p{position:absolute;left:0;right:0;bottom:22px;display:flex;justify-content:center;gap:8px 18px;margin:0;font-size:15px;text-shadow:0 1px 3px rgba(0,0,0,.9)}
#bench p .good{color:#7ee2a8}#bench p .bad{color:#ff9a80}
body.benching :is(#tips,#arms,#aim,#loot,#crate,#carmark,#board){visibility:hidden}
#fit{display:flex;align-items:center;gap:8px;color:#fff;font:600 13px/1 system-ui,sans-serif;text-shadow:0 1px 3px rgba(0,0,0,.75)}#arms #fit svg{height:17px}#fit[hidden]{display:none}#fit.fresh{color:#ffce54}#arms #fit kbd{width:auto;padding:4px 8px;border-radius:7px;background:rgba(14,16,19,.72);font:700 13px/1.1 system-ui,sans-serif}#arms #fit.fresh kbd{background:#ffce54;color:#14171a}`;
