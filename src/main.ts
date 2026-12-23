// 入口路由：主面板 (#/) 与月台 (#/deck) 共用一个 bundle
import "./style.css";
import { initDeck } from "./ui/deck";
import { initMain } from "./ui/main";

if (location.hash === "#/deck") {
  initDeck();
} else {
  initMain();
}
