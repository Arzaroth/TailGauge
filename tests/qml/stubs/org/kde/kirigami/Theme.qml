pragma Singleton
import QtQuick

QtObject {
    readonly property color textColor: "black"
    readonly property color negativeTextColor: "red"
    readonly property color highlightColor: "steelblue"
    readonly property color backgroundColor: "white"
    readonly property font smallFont: Qt.font({pointSize: 8})
}
