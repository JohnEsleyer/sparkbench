#include <Arduino.h>

void setup() {
    pinMode(2, INPUT_PULLUP);
    pinMode(13, OUTPUT);
    Serial.begin(9600);
    Serial.println("02: Button Pullup Toggle");
}

void loop() {
    int pressed = (digitalRead(2) == LOW);
    digitalWrite(13, pressed ? HIGH : LOW);
    delay(50);
}
