import { useState } from "react";
import Panel from "./Panel";
import New from "./New";
import "./css/variables.css"

const PANEL = 0;
const NEW = 1;

export default function App() {
    const [screen, setScreen] = useState(PANEL);
    return (<>
        { screen == PANEL && (<Panel toNew={() => setScreen(NEW)}/>)}
        { screen == NEW   && (<New toPanel={() => setScreen(PANEL)}/>)}
    </>)
}