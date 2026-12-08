#include <Arduino.h>

void setup() {
    pinMode(9, OUTPUT);
    Serial.begin(9600);
    Serial.println("03: Potentiometer PWM Dimmer");
}

void loop() {
    int adc = analogRead(A0);
    int pwm = map(adc, 0, 1023, 0, 255);
    analogWrite(9, pwm);
    Serial.print("ADC: ");
    Serial.print(adc);
    Serial.print(" PWM: ");
    Serial.println(pwm);
    delay(100);
}
