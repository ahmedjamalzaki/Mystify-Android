# Keep JNI and native bridge symbols intact when R8/ProGuard is enabled in Stable S2.
-keepclasseswithmembernames class * {
    native <methods>;
}
-keep class com.mystify.android.** { *; }
