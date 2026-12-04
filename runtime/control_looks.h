#ifndef GRKU_CONTROL_LOOKS_H
#define GRKU_CONTROL_LOOKS_H
/* The commands of the Wi-Fi service for the effects (grku_core::abi,
   CONTROL_LOOKS_READ to CONTROL_LOOKS_ORDER, and CONTROL_LOOK_APPLY). The
   App task answers them in its poll of the mailbox (runtime/control.h). They
   read the effect list, set the choice of an effect as its checkbox and
   Order in MENU do (runtime/effects.h), and commit an effect as Film Look
   in ADJ does: no command reads the card, loads an effect, or
   removes one. A new, changed, or removed effect file applies at the next
   start (runtime/install_effects.h).

   The key of an effect is the ID of its choice in the settings table: the
   state ID of CORE.EFFECT.<its ID>. */
static u32 control_looks_key(volatile u32 *h,u32 effect) {
    volatile u32 *t=settings_table(h);
    u32 handle=effects_handle(h,effect);
    return t && handle<t[0] ? t[SETTINGS_ENTRY(handle)] : 0;
}
/* The effect of a key, or EFFECTS_LISTED without one. */
static u32 control_looks_effect(volatile u32 *h,u32 key) {
    u32 n=effects_count(h), i;
    for(i=0;key && i<n;++i) if(control_looks_key(h,i)==key) return i;
    return EFFECTS_LISTED;
}
static u32 control_looks_read(volatile u32 *h,u8 *out,u32 *length) {
    u32 n=effects_count(h), i, at=GRKU_CONTROL_LOOKS_HEADER, selected=0, codes=0, names;
    u32 active=h[GRKU_HOST_CAPABILITIES/4]&GRKU_CORE_TONE_BIT ? h[GRKU_HOST_ACTIVE/4] : 0;
    if(n>EFFECTS_LISTED) return GRKU_CONTROL_INVALID;
    for(i=0;i<n;++i,at+=GRKU_CONTROL_LOOK_ENTRY) {
        u32 record=effects_record(h,i), key=control_looks_key(h,i);
        if(active && record!=EFFECTS_NO_RECORD && active==tone_record(h,record+1)) selected=key;
        control_put(out+at,key);
        control_put(out+at+4,effects_choice(h,i));
        control_put(out+at+8,record!=EFFECTS_NO_RECORD);
    }
    /* One word for each recipe and dial set that names an effect, and the
       name words of a recipe while the payload has room for them after the
       words of the uses still to come. */
    for(i=0;i<GRKU_RECIPE_SLOTS;++i) {
        u32 word=h[GRKU_HOST_RECIPES/4+i*GRKU_RECIPE_WORDS];
        if((word&RECIPE_USED) && RECIPE_LOOK(word)==RECIPE_LOOK_EFFECT) ++codes;
    }
    for(i=1;i<=GRKU_DIAL_USER_MODES;++i)
        if(dial_has_set(h,i) && dial_set(h,i)[GRKU_DIAL_SET_CORE+CORE_SETTING(GRKU_CORE_TONE)]&GRKU_DIAL_SET_EFFECT) ++codes;
    names=GRKU_CONTROL_PAYLOAD_BYTES-at-4*codes;
    for(i=0;i<GRKU_RECIPE_SLOTS;++i) {
        u32 word=h[GRKU_HOST_RECIPES/4+i*GRKU_RECIPE_WORDS], use, w;
        if(!(word&RECIPE_USED) || RECIPE_LOOK(word)!=RECIPE_LOOK_EFFECT) continue;
        use=RECIPE_CODE(word)|(i+1U)<<GRKU_CONTROL_USE_ORIGIN_SHIFT|RECIPE_NUMBER(word)<<GRKU_CONTROL_USE_NUMBER_SHIFT;
        if(names>=4U*GRKU_RECIPE_NAME_WORDS) use|=GRKU_CONTROL_USE_NAMED;
        control_put(out+at,use); at+=4;
        if(use&GRKU_CONTROL_USE_NAMED) {
            for(w=0;w<GRKU_RECIPE_NAME_WORDS;++w,at+=4) control_put(out+at,recipe_name_at(h,i)[w]);
            names-=4U*GRKU_RECIPE_NAME_WORDS;
        }
    }
    for(i=1;i<=GRKU_DIAL_USER_MODES;++i) {
        u32 effect=dial_has_set(h,i) ? dial_set(h,i)[GRKU_DIAL_SET_CORE+CORE_SETTING(GRKU_CORE_TONE)] : 0;
        if(effect&GRKU_DIAL_SET_EFFECT) {
            control_put(out+at,(effect&~GRKU_DIAL_SET_EFFECT)|i<<GRKU_CONTROL_USE_ORIGIN_SHIFT|GRKU_CONTROL_USE_DIAL);
            at+=4;
        }
    }
    control_put(out,n);
    control_put(out+4,selected);
    control_put(out+8,h[GRKU_HOST_STATE_CHANGES/4]);
    control_put(out+12,codes);
    *length=at;
    return 0;
}
static u32 control_looks_turn(volatile u32 *h,const u8 *payload,u32 length) {
    u32 effect, off;
    if(length!=8) return GRKU_CONTROL_BAD_LENGTH;
    effect=control_looks_effect(h,control_word(payload));
    off=control_word(payload+4);
    if(off>1) return GRKU_CONTROL_INVALID;
    if(effect==EFFECTS_LISTED) return GRKU_CONTROL_CHANGED;
    CONTROL_UNBLOCKED(h);
    if(effects_off(h,effect)!=off) effects_turn(h,effect,off);
    return 0;
}
/* Each listed effect once, in the new order: its row is its position, as
   effects_move gives it. */
static u32 control_looks_order(volatile u32 *h,const u8 *payload,u32 length) {
    u8 order[EFFECTS_LISTED];
    u32 n=effects_count(h), i, j;
    if(n>EFFECTS_LISTED || length!=4*n) return n>EFFECTS_LISTED ? GRKU_CONTROL_INVALID : GRKU_CONTROL_CHANGED;
    for(i=0;i<n;++i) {
        u32 effect=control_looks_effect(h,control_word(payload+4*i));
        if(effect==EFFECTS_LISTED) return GRKU_CONTROL_CHANGED;
        for(j=0;j<i;++j) if(order[j]==effect) return GRKU_CONTROL_INVALID;
        order[i]=(u8)effect;
    }
    CONTROL_UNBLOCKED(h);
    for(i=0;i<n;++i) {
        u32 choice=(i+1U)<<1|effects_off(h,order[i]);
        if(effects_choice(h,order[i])!=choice) setting_store(h,effects_handle(h,order[i]),choice);
    }
    return 0;
}
/* Commit an effect as Film Look, as its row of Film Look in ADJ does, Follow
   Film included. ADJ lists only an effect that is On and has a record: an
   effect that is Off does not show there, and one without a record waits for
   the next start. */
static u32 control_looks_apply(volatile u32 *h,const u8 *payload,u32 length) {
    u32 effect, record, was=h[GRKU_HOST_ACTIVE/4];
    if(length!=4) return GRKU_CONTROL_BAD_LENGTH;
    effect=control_looks_effect(h,control_word(payload));
    if(effect==EFFECTS_LISTED) return GRKU_CONTROL_CHANGED;
    record=effects_record(h,effect);
    if(effects_off(h,effect) || record==EFFECTS_NO_RECORD) return GRKU_CONTROL_INVALID;
    CONTROL_UNBLOCKED(h);
    setting_store(h,GRKU_CORE_TONE,record+1);
    follow_film(h,was);
    return 0;
}
/* The commands of the effects. */
static u32 control_looks(volatile u32 *h,struct control_request *request,u32 *length) {
    switch(request->command) {
    case GRKU_CONTROL_LOOKS_READ:
        return request->length ? GRKU_CONTROL_BAD_LENGTH : control_looks_read(h,request->payload,length);
    case GRKU_CONTROL_LOOK_TURN: return control_looks_turn(h,request->payload,request->length);
    case GRKU_CONTROL_LOOKS_ORDER: return control_looks_order(h,request->payload,request->length);
    case GRKU_CONTROL_LOOK_APPLY: return control_looks_apply(h,request->payload,request->length);
    default: return GRKU_CONTROL_UNSUPPORTED;
    }
}
#endif
