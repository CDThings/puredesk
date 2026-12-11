// 入口路由：主面板 (#/)、收纳盒 (#/box/<id>) 与月台 (#/deck) 共用一个 bundle
import "./style.css";
import { initBox } from "./ui/box";
import { initDeck } from "./ui/deck";
import { initMain } from "./ui/main";

const m = location.hash.match(/^#\/box\/(.+)$/);
if (m) {
  initBox(decodeURIComponent(m[1]));
} else if (location.hash === "#/deck") {
  initDeck();
} else {
  initMain();
}
