# Keep JNI bridge symbols intact when ProGuard/R8 is enabled.
-keep class com.animcraft.app.NativeBridge {
    public native <methods>;
    public <methods>;
}
