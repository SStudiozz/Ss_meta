# SS_META – keep native methods and logging classes
-keep class com.sstudiozz.ssmeta.NativeBridge { *; }
-keepclassmembers class * {
    native <methods>;
}
