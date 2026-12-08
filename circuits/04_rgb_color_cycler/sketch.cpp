#include <Arduino.h>

int step_val = 0;

void setup() {
    pinMode(9, OUTPUT);
    pinMode(10, OUTPUT);
    pinMode(11, OUTPUT);
    Serial.begin(9600);
    Serial.println("04: RGB Color Cycler");
}

void loop() {
    int r = (step_val) % 255;
    int g = (step_val + 85) % 255;
    int b = (step_val + 170) % 255;
    analogWrite(9, r);
    analogWrite(10, g);
    analogWrite(11, b);
    step_val = (step_val + 15) % 255;
    delay(80);
}
