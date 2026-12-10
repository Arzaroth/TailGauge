pragma Singleton
import QtQuick

QtObject {
    readonly property int gridUnit: 18
    readonly property int smallSpacing: 4
    readonly property int largeSpacing: 8
    readonly property int cornerRadius: 4
    readonly property int shortDuration: 100
    readonly property QtObject iconSizes: QtObject {
        readonly property int small: 16
        readonly property int medium: 32
    }
}
