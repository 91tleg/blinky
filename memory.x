/* STM32H753ZI memory map. cortex-m-rt's link.x reads this file. */
MEMORY
{
    FLASH : ORIGIN = 0x08000000, LENGTH = 2048K   /* 2 banks of 1 MB */
    RAM   : ORIGIN = 0x24000000, LENGTH = 512K    /* AXI SRAM (D1 domain) */
}
