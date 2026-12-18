# Pertahankan kontrak JNA dan generated UniFFI bindings agar tidak rusak oleh R8/ProGuard.
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.Structure {
    public <fields>;
    public <init>(...);
}
-keepclassmembers class * implements com.sun.jna.Library {
    public <methods>;
}
-dontwarn com.sun.jna.**

-keep class uniffi.opendigicam_core.** { *; }
-keepclassmembers class uniffi.opendigicam_core.** { *; }
