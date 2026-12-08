#ifndef ARDUINO_H
#define ARDUINO_H

#include <stdint.h>
#include <stdio.h>
#include <string.h>

#ifdef __cplusplus
extern "C" {
#endif

#define INPUT 0
#define OUTPUT 1
#define INPUT_PULLUP 2

#define LOW 0
#define HIGH 1

#define A0 14
#define A1 15
#define A2 16
#define A3 17
#define A4 18
#define A5 19

void crabboard_pin_mode(uint8_t pin, uint8_t mode);
void crabboard_digital_write(uint8_t pin, uint8_t val);
int crabboard_digital_read(uint8_t pin);
int crabboard_analog_read(uint8_t pin);
void crabboard_analog_write(uint8_t pin, int val);
void crabboard_delay(uint32_t ms);
uint32_t crabboard_millis(void);
void crabboard_serial_print(const char* s);
void crabboard_servo_write(uint8_t pin, int angle);

void setup(void);
void loop(void);

#ifdef __cplusplus
}

inline void pinMode(uint8_t pin, uint8_t mode) { crabboard_pin_mode(pin, mode); }
inline void digitalWrite(uint8_t pin, uint8_t val) { crabboard_digital_write(pin, val); }
inline int digitalRead(uint8_t pin) { return crabboard_digital_read(pin); }
inline int analogRead(uint8_t pin) { return crabboard_analog_read(pin); }
inline void analogWrite(uint8_t pin, int val) { crabboard_analog_write(pin, val); }
inline void delay(uint32_t ms) { crabboard_delay(ms); }
inline uint32_t millis() { return crabboard_millis(); }

inline long map(long x, long in_min, long in_max, long out_min, long out_max) {
    if (in_max == in_min) return out_min;
    return (x - in_min) * (out_max - out_min) / (in_max - in_min) + out_min;
}

inline long constrain(long x, long a, long b) {
    if (x < a) return a;
    if (x > b) return b;
    return x;
}

class SerialClass {
public:
    void begin(unsigned long) {}
    void print(const char* s) { crabboard_serial_print(s); }
    void print(int v) {
        char buf[32];
        snprintf(buf, sizeof(buf), "%d", v);
        crabboard_serial_print(buf);
    }
    void print(long v) {
        char buf[32];
        snprintf(buf, sizeof(buf), "%ld", v);
        crabboard_serial_print(buf);
    }
    void print(unsigned long v) {
        char buf[32];
        snprintf(buf, sizeof(buf), "%lu", v);
        crabboard_serial_print(buf);
    }
    void println(const char* s) {
        crabboard_serial_print(s);
        crabboard_serial_print("\n");
    }
    void println(int v) {
        print(v);
        crabboard_serial_print("\n");
    }
    void println(long v) {
        print(v);
        crabboard_serial_print("\n");
    }
    void println(unsigned long v) {
        print(v);
        crabboard_serial_print("\n");
    }
    void println() {
        crabboard_serial_print("\n");
    }
};

static SerialClass Serial;

class Servo {
    uint8_t _pin = 255;
public:
    void attach(uint8_t pin) {
        _pin = pin;
        crabboard_pin_mode(pin, OUTPUT);
    }
    void write(int angle) {
        if (_pin != 255) {
            crabboard_servo_write(_pin, angle);
        }
    }
};

#endif // __cplusplus
#endif // ARDUINO_H
